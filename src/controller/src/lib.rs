use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLL_CTL_ADD, EPOLLIN, EPOLLET};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{AsRawFd, RawFd};
use request::Request;
use response::Response;
use std::ptr;

pub struct EpollController {
    epoll_fd: RawFd,
    connections: HashMap<RawFd, TcpStream>,
}

impl EpollController {
    pub fn new() -> std::io::Result<Self> {
        let epoll_fd = unsafe { epoll_create1(0) };
        if epoll_fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self {
            epoll_fd,
            connections: HashMap::new(),
        })
    }

    pub fn run(&mut self, listener: TcpListener) -> std::io::Result<()> {
        // Ajouter le listener au epoll
        self.add_fd(listener.as_raw_fd(), (EPOLLIN | EPOLLET) as u32)?;
    
        let mut events = vec![epoll_event { events: 0, u64: 0 }; 1024];
    
        loop {
            let nfds = self.wait(&mut events)?;
            for n in 0..nfds {
                let fd = events[n].u64 as RawFd;
    
                if fd == listener.as_raw_fd() {
                    // Nouvelle connexion
                    self.handle_new_connection(&listener)?;
                } else {
                    // Données d'un client existant
                    self.handle_client_data(fd)?;
                }
            }
        }
    }
    
    //ici add_fd : Ajoute un descripteur de fichier (fd) à epoll avec les événements à surveiller (par exemple, lecture ou écriture).
    fn add_fd(&self, fd: RawFd, events: u32) -> std::io::Result<()> {
        let mut ev = epoll_event { events, u64: fd as u64 };
        let res = unsafe { epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut ev) };
        if res < 0 {
            eprintln!("Erreur epoll_ctl : Impossible d'ajouter le fd {}", fd);
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    //Attend et renvoie les événements déclenchés. by sedia

    fn wait(&self, events: &mut [epoll_event]) -> std::io::Result<usize> {
        let nfds = unsafe { epoll_wait(self.epoll_fd, events.as_mut_ptr(), events.len() as i32, -1) };
        if nfds < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(nfds as usize)
    }

    // Gère l'ajout de nouvelles connexions entrantes. by sedia

    fn handle_new_connection(&mut self, listener: &TcpListener) -> std::io::Result<()> {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(true)?;
                let client_fd = stream.as_raw_fd();
                self.connections.insert(client_fd, stream);
                self.add_fd(client_fd, (EPOLLIN | EPOLLET) as u32)?;
                println!("Nouvelle connexion");
            }
            Err(e) => eprintln!("Erreur lors de l'acceptation : {}", e),
        }
        Ok(())
    }


    //ici je traite les données cliients connectés
    fn handle_client_data(&mut self, fd: RawFd) -> std::io::Result<()> {
        // Extraire le flux mutablement
        if let Some(mut stream) = self.connections.remove(&fd) {
            let mut buffer = [0u8; 1024];
            match stream.read(&mut buffer) {
                Ok(0) => {
                    // Déconnexion du client
                    println!("Client déconnecté");
                }
                Ok(bytes_read) => {
                    if let Some(request) = Request::parse(&buffer[..bytes_read]) {
                        println!("Requête reçue pour : {}", request.path);
    
                        // Appeler la méthode pour servir un fichier statique
                        let response = self.serve_static_file(&request.path);
    
                        // Écrire la réponse dans le flux client
                        stream.write_all(response.to_http().as_bytes())?;
                    }
                }
                Err(e) => eprintln!("Erreur de lecture : {}", e),
            }
            // Réinsérer le flux dans la collection après usage
            self.connections.insert(fd, stream);
        }
        Ok(())
    }
    
    pub fn serve_static_file(&self, path: &str) -> Response {
        // Répertoire racine pour les fichiers statiques
        let root_directory = "templates"; // Remplace ce chemin si nécessaire
        let full_path = format!("{}/{}", root_directory, "index.html");
        println!("sedia{}", full_path);

        // Vérifier si le fichier existe et lire son contenu
        match std::fs::read_to_string(&full_path) {
            Ok(content) => {
                // Déterminer le type MIME (ajustable avec utils)
                let mime_type = utils::get_mime_type(&full_path);

                // Retourner une réponse HTTP 200 avec le contenu
                let mut response = Response::new(200, content);
                response.headers.push(("Content-Type".to_string(), mime_type.to_string()));
                response
            }
            Err(_) => {
                // Si le fichier n'existe pas, retourner une réponse 404
                Response::new(404, "File Not Found".to_string())
            }
        }
    }


}
