use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{AsRawFd, RawFd};
use std::{ffi::CString, ptr};
use libc::*;


pub fn server() -> std::io::Result<()> {
    // Étape 1 : Créer un TcpListener
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    listener.set_nonblocking(true)?;

    println!("Serveur démarré sur http://127.0.0.1:8080");

    // Étape 2 : Initialiser epoll
    let epoll_fd = unsafe { epoll_create1(0) };
    if epoll_fd < 0 {
        panic!("Erreur lors de la création de epoll");
    }

    let mut connections: HashMap<RawFd, TcpStream> = HashMap::new();

    // Étape 3 : Ajouter le listener au epoll
    let mut ev = epoll_event {
        events: (EPOLLIN | EPOLLET) as u32,
        u64: listener.as_raw_fd() as u64,
    };
    unsafe {
        if epoll_ctl(epoll_fd, EPOLL_CTL_ADD, listener.as_raw_fd(), &mut ev) < 0 {
            panic!("Erreur lors de l'ajout de listener à epoll");
        }
    }

    // Buffer pour stocker les événements
    let mut events = vec![epoll_event { events: 0, u64: 0 }; 1024];

    loop {
        // Étape 4 : Attendre les événements
        let nfds = unsafe { epoll_wait(epoll_fd, events.as_mut_ptr(), events.len() as i32, -1) };
        if nfds < 0 {
            eprintln!("Erreur lors de epoll_wait");
            continue;
        }

        for n in 0..nfds as usize {
            let event = events[n];
            let fd = event.u64 as RawFd;

            if fd == listener.as_raw_fd() {
                // Nouvelle connexion entrante
                match listener.accept() {
                    Ok((stream, addr)) => {
                        println!("Nouvelle connexion de {}", addr);
                        stream.set_nonblocking(true)?;

                        let client_fd = stream.as_raw_fd();
                        connections.insert(client_fd, stream);

                        // Ajouter le client à epoll
                        let mut ev = epoll_event {
                            events: (EPOLLIN | EPOLLET) as u32,
                            u64: client_fd as u64,
                        };
                        unsafe {
                            if epoll_ctl(epoll_fd, EPOLL_CTL_ADD, client_fd, &mut ev) < 0 {
                                eprintln!("Erreur lors de l'ajout du client à epoll");
                            }
                        }
                    }
                    Err(e) => eprintln!("Erreur lors de l'acceptation d'une connexion : {}", e),
                }
            } else {
                // Données disponibles sur un client existant
                if let Some(mut stream) = connections.get_mut(&fd) {
                    let mut buffer = [0u8; 1024];
                    match stream.read(&mut buffer) {
                        Ok(0) => {
                            // Le client a fermé la connexion
                            println!("Client déconnecté");
                            connections.remove(&fd);

                            unsafe {
                                epoll_ctl(epoll_fd, EPOLL_CTL_DEL, fd, ptr::null_mut());
                            }
                        }
                        Ok(bytes_read) => {
                            println!("Reçu : {}", String::from_utf8_lossy(&buffer[..bytes_read]));

                            // Répondre au client
                            let response = b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nHello, world!";
                            stream.write_all(response)?;
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            // Pas de données supplémentaires pour l'instant
                        }
                        Err(e) => {
                            eprintln!("Erreur lors de la lecture des données : {}", e);
                            connections.remove(&fd);

                            unsafe {
                                epoll_ctl(epoll_fd, EPOLL_CTL_DEL, fd, ptr::null_mut());
                            }
                        }
                    }
                }
            }
        }
    }
}