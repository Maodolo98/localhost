use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use libc::{epoll_create1, epoll_ctl, epoll_wait, EPOLLIN, EPOLL_CTL_ADD, close};
use std::os::unix::io::AsRawFd;

const MAX_EVENTS: usize = 10;

pub fn start_server(address: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Créer un TcpListener pour écouter sur un port spécifique
    let listener = TcpListener::bind(address)?;
    println!("Server is running on {}", address);

    // Configurer epoll
    let epoll_fd = unsafe { epoll_create1(0) };
    if epoll_fd == -1 {
        return Err("Failed to create epoll".into());
    }

    // Ajouter le listener au epoll
    let listener_fd = listener.as_raw_fd();
    let mut event = libc::epoll_event {
        events: EPOLLIN as u32,
        u64: listener_fd as u64,
    };
    unsafe {
        if epoll_ctl(epoll_fd, EPOLL_CTL_ADD, listener_fd, &mut event) == -1 {
            unsafe { close(epoll_fd) }; // Nettoyage
            return Err("Failed to add listener to epoll".into());
        }
    }

    // Boucle principale du serveur
    let mut events: Vec<libc::epoll_event> = vec![unsafe { std::mem::zeroed() }; MAX_EVENTS];
    loop {
        let num_events = unsafe {
            epoll_wait(epoll_fd, events.as_mut_ptr(), MAX_EVENTS as i32, -1)
        };

        if num_events < 0 {
            unsafe { close(epoll_fd) }; // Nettoyage
            return Err("Failed to wait on epoll".into());
        }

        for i in 0..num_events as usize {
            let event = events[i];
            let fd = event.u64 as i32;

            if fd == listener_fd {
                // Accepter les connexions entrantes
                match listener.accept() {
                    Ok((stream, _)) => {
                        println!("Accepted connection");

                        let client_fd = stream.as_raw_fd();
                        let mut client_event = libc::epoll_event {
                            events: EPOLLIN as u32,
                            u64: client_fd as u64,
                        };

                        unsafe {
                            if epoll_ctl(epoll_fd, EPOLL_CTL_ADD, client_fd, &mut client_event) == -1 {
                                eprintln!("Failed to add client to epoll");
                                continue;
                            }
                        }
                    },
                    Err(e) => eprintln!("Failed to accept connection: {}", e),
                }
            } else {
                // Traiter les données du client
                let stream = unsafe { TcpStream::from_raw_fd(fd) };
                if let Err(e) = handle_client(stream) {
                    eprintln!("Error handling client: {}", e);
                }
            }
        }
    }
}

fn handle_client(mut stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = [0; 512];

    // Lire la requête
    let bytes_read = stream.read(&mut buffer)?;
    if bytes_read == 0 {
        return Ok(());
    }

    // Envoyer une réponse simple
    let response = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\nHello, World!";
    stream.write_all(response.as_bytes())?;

    Ok(())
}
