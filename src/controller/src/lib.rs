use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLL_CTL_ADD, EPOLLIN, EPOLLET};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{AsRawFd, RawFd};
use std::path::Path;
use request::Request;
use response::Response;
use std::{fs, ptr};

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
        if let Some(mut stream) = self.connections.get_mut(&fd) {
            let mut buffer = [0u8; 4096]; // Augmenter la taille si nécessaire
            match stream.read(&mut buffer) {
                Ok(0) => {
                    // Déconnexion
                    self.connections.remove(&fd);
                    println!("Client déconnecté");
                }
                Ok(bytes_read) => {
                    if let Some(request) = Request::parse(&buffer[..bytes_read]) {
                        if let Some(request) = Request::parse(&buffer[..bytes_read]) {
                            // Ici, nous gérons la réponse, mais en déplaçant la logique de lecture de fichier dans une méthode séparée.
                            let response = self.handle_request(&request);
                            stream.write_all(response.to_http().as_bytes())?;
                        } else {
                            eprintln!("Requête invalide reçue !");
                        }
                    } else {
                        eprintln!("Requête invalide reçue !");
                    }
                }
                Err(e) => eprintln!("Erreur de lecture : {}", e),
            }
        }
        Ok(())
    }
   

    fn handle_request(&self, request: &Request) -> Response {
        match request.path.as_str() {
            "/" => self.serve_file("templates/index.html"),
            _ => self.serve_file(&format!("templates{}", request.path)),
        }
    }

    // Cette fonction effectue uniquement une lecture du fichier, donc elle peut emprunter immuablement `self`.
    fn serve_file(&self, path: &str) -> Response {
        use std::fs;
        use std::path::Path;
        
        let file_path = Path::new(path);
        
        if file_path.exists() && file_path.is_file() {
            let mut file = fs::File::open(file_path).expect("Impossible d'ouvrir le fichier");
            let mut content = String::new();
            file.read_to_string(&mut content).expect("Impossible de lire le fichier");

            // Retourner la réponse avec le contenu du fichier
            Response::new(200, content)
        } else {
            // Si le fichier n'existe pas, renvoyer une erreur 404
            Response::new(404, "Fichier non trouvé".to_string())
        }
    }


}
