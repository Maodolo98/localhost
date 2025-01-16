use config::RouteConfig;
use libc::SYS_process_mrelease;
use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLLET, EPOLLIN, EPOLL_CTL_ADD};
use mime_guess::from_path;
use request::Request;
use response::Response;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::io::{AsRawFd, RawFd};
use std::path;
use std::path::Path;
use std::process::{Command, Stdio};
use utils::*;

pub struct EpollController {
    epoll_fd: RawFd,
    connections: HashMap<RawFd, TcpStream>,
}

#[derive(Deserialize)]
struct DeleteRequest {
    path: String,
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
        let mut ev = epoll_event {
            events,
            u64: fd as u64,
        };
        let res = unsafe { epoll_ctl(self.epoll_fd, EPOLL_CTL_ADD, fd, &mut ev) };
        if res < 0 {
            eprintln!("Erreur epoll_ctl : Impossible d'ajouter le fd {}", fd);
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    //Attend et renvoie les événements déclenchés. by sedia

    fn wait(&self, events: &mut [epoll_event]) -> std::io::Result<usize> {
        let nfds =
            unsafe { epoll_wait(self.epoll_fd, events.as_mut_ptr(), events.len() as i32, -1) };
        if nfds < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(nfds as usize)
    }

    // Gère l'ajout de nouvelles connexions entrantes. by sedia

    fn handle_new_connection(&mut self, listener: &TcpListener) -> std::io::Result<()> {
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(true)?;
                let client_fd = stream.as_raw_fd();
                self.connections.insert(client_fd, stream.try_clone()?);
                self.add_fd(client_fd, (EPOLLIN | EPOLLET) as u32)?;

                // Construire une réponse HTTP avec un cookie

                stream.flush()?;

                // println!("Nouvelle connexion, fd={}", client_fd);
            }
            Err(e) => eprintln!("Erreur lors de l'acceptation : {}", e),
        }
        Ok(())
    }
    fn handle_client_data(&mut self, fd: RawFd) -> std::io::Result<()> {
        // Retirer la connexion du HashMap pour éviter les emprunts mutables ultérieurs
        if let Some(mut stream) = self.connections.remove(&fd) {
            let mut buffer = [0u8; 4096];
            match stream.read(&mut buffer) {
                Ok(0) => {
                    // Déconnexion
                    println!("Client déconnecté");
                }
                Ok(bytes_read) => {
                    let response;
                    if let Some(request) = Request::parse(&buffer[..bytes_read]) {
                        // Appeler `handle_request` avec un emprunt immuable sur `self`
                        response = self.handle_request(&request, fd);
                        // Écrire la réponse dans le flux
                    } else {
                        // Cas d'une requête invalide (400 Bad Request)
                        let error_page = self.generate_error_page(400);

                        response = Response::new(400, error_page.into());
                    }
                    stream.write_all(&response.to_http())?;
                }
                Err(e) => eprintln!("Erreur de lecture : {}", e),
            }

            // Remettre la connexion dans le HashMap après traitement
            self.connections.insert(fd, stream);
        }
        Ok(())
    }

    //ici handle request permet de parser le fichier html necessaire pour un path donné

    fn handle_request(&self, request: &Request, fd: RawFd) -> Response {
        let config_path = "config.JSON";
        let config = match load_config(config_path) {
            Ok(config) => config,
            Err(_) => {
                panic!("Erreur lors du chargement du fichier de configuration");
            }
        };

        // Charger les routes depuis la configuration
        let mut routes: Vec<RouteConfig> = vec![];
        let mut limits: Option<usize> = Some(0);
        for server in config.server {
            let server_routes = server.routes;
            if server_routes.is_empty() {
                eprintln!("Aucune route définie dans la configuration.");
                panic!("Aucune route définie");
            }
            routes.extend(server_routes);
            limits = server.client_body_limit;
        }
        match request.path.as_str() {
            "/upload" if request.method == "POST" => self.handle_upload(&request, limits),
            "/uploads" if &request.method == "DELETE" => self.handle_delete(request),
            "/" => self.serve_file("src/templates/index.html", fd),
            "/config" => {
                let config_path = Path::new("config.JSON");
                if config_path.exists() {
                    return self.serve_file(config_path.to_str().unwrap(), fd);
                } else {
                    let error_page = self.generate_error_page(500);
                    return Response::new(500, error_page.into());
                }
            }
            path if path.ends_with(".css") => {
                // Serve CSS files from the static directory
                self.serve_file(&format!("src/templates{}", path), fd)
            }
            path if path.ends_with(".js") => self.serve_file(&format!("src/templates{}", path), fd),
            path if path.ends_with(".png") || path.ends_with(".jpg") => {
                self.serve_file(&format!("src/templates{}", path), fd)
            }

           /*  path if path.ends_with(".py") || path.ends_with(".php") => {
                // Si le fichier est un script Python ou PHP, on l'exécute en tant que CGI
                let body: Option<&Vec<u8>> = if request.method == "POST" {
                    // Assurez-vous de travailler directement avec Option<&Vec<u8>>
                    request.body.as_ref().and_then(|body| Some(body))
                } else {
                    None
                };

        
                match EpollController::execute_cgi(path,body) {
                    Ok(output) => {
                        // Retourner la sortie du script comme réponse
                        Response::new(200, output.into_bytes())
                            .add_header("Content-Type", "text/html")
                    }
                    Err(error) => {
                        // Si une erreur se produit, renvoyer une erreur 500 avec le message d'erreur
                        let error_page = self.generate_error_page(500);
                        Response::new(500, error_page.into())
                    }
                }
            }
            /*  _ => { */
                // Renvoyer une page d'erreur générique avec le code 404
                let error_page = self.generate_error_page(404);
                Response::new(404, error_page.into())
            } */
            path => {
                // Vérifier si le chemin existe dans les configurations
                // Trouver la route la plus spécifique correspondant au chemin
                let matching_route = routes
                    .iter()
                    .filter(|r| path.starts_with(&r.path)) // On ne garde que les routes dont le path est un préfixe
                    .max_by_key(|r| r.path.len()); // Prioriser les chemins les plus longs (plus spécifiques)

                if let Some(route) = matching_route {
                    // Vérifier si une redirection est activée pour cette route
                    if let Some(ref redirection) = route.redirection {
                        if redirection.enabled {
                            // Retourner une réponse HTTP 301 (redirection permanente)
                            let location = redirection.to.clone();
                            println!("Redirection activée : {} -> {}", route.path, location);
                            return Response::new(301, b"Redirection".to_vec())
                                .add_header("Location", &location);
                        } else {
                            //println!("Redirection désactivée pour la route : {}", route.path);
                        }
                    }

                    if let Some(root_directory) = &route.root_directory {
                        let relative_path =
                            path.trim_start_matches(&route.path).trim_start_matches('/');
                        let full_path = format!("{}/{}", root_directory, relative_path);

                        if Path::new(&full_path).exists() {
                            if Path::new(&full_path).is_dir() {
                                if let Some(methods) = &route.methods {
                                    if !methods.contains(&request.method) {
                                        let error_page = self.generate_error_page(405);
                                        return Response::new(405, error_page.into())
                                            .add_header("Content-Type", "text/html")
                                            .add_header("Allow", &methods.join(", "));
                                    }
                                }
                                if let Some(default_file) = &route.default_file {
                                    // Si un fichier par défaut est défini, vérifier son existence
                                    let default_file_path =
                                        format!("{}/{}", full_path, default_file);
                                    if Path::new(&default_file_path).exists() {
                                        // Servir le fichier par défaut
                                        return self.serve_file(&default_file_path, fd);
                                    } else {
                                        // Si le fichier par défaut est introuvable, renvoyer une erreur 404
                                        let error_page = self.generate_error_page(404);
                                        return Response::new(404, error_page.into());
                                    }
                                }

                                if route.directory_listing.unwrap() {
                                    // Si la liste des répertoires est activée, afficher son contenu

                                    // Calculer le base_url (chemin actuel dans le navigateur)
                                    let base_url = format!(
                                        "{}/{}",
                                        route.path.trim_end_matches('/'),
                                        relative_path.trim_start_matches('/')
                                    );
                                    let content = self.cgi_list_directory(&full_path, &base_url);
                                    Response::new(200, content.into_bytes())
                                        .add_header("Content-Type", "text/html")
                                } else if let Some(default_file) = &route.default_file {
                                    // Si un fichier par défaut est défini, servir ce fichier
                                    let default_file_path =
                                        format!("{}/{}", full_path, default_file);
                                    self.serve_file(&default_file_path, fd)
                                } else {
                                    // Sinon, afficher une erreur 403 (accès refusé)
                                    let error_page = self.generate_error_page(403);
                                    Response::new(403, error_page.into())
                                }
                            } else {
                                // Si c'est un fichier, le servir directement
                                self.serve_file(&full_path, fd)
                            }
                        } else {
                            // Le chemin n'existe pas, renvoyer une erreur 404
                            let error_page = self.generate_error_page(404);
                            Response::new(404, error_page.into())
                        }
                    } else {
                        // Si la route n'a pas de répertoire racine, renvoyer une erreur
                        let error_page = self.generate_error_page(404);
                        Response::new(404, error_page.into())
                    }
                } else {
                    print!("bcjhdjdjd");

                    // Si aucune route ne correspond, retourner une erreur 404
                    let error_page = self.generate_error_page(404);
                    Response::new(404, error_page.into())
                }
            }
        }
    }

    fn execute_cgi(file_path: &str, body: Option<&Vec<u8>>) -> Result<String, String> {
        // Déterminer le type de script en fonction de l'extension
        let command = if file_path.ends_with(".py") {
            "python3"
        } else if file_path.ends_with(".php") {
            "php"
        } else {
            return Err(format!(
                "Extension de fichier non prise en charge : {}",
                file_path
            ));
        };

        // Lancer le processus pour le script (Python ou PHP)
        let mut process = Command::new(command)
            .arg(file_path) // Passer le chemin du fichier comme argument
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Erreur lors du lancement du processus : {}", e))?;

        // Si un body est fourni, écrire dans l'entrée standard du processus
        if let Some(body) = body {
            if let Some(stdin) = process.stdin.as_mut() {
                stdin
                    .write_all(body)
                    .map_err(|e| format!("Erreur d'écriture sur stdin : {}", e))?;
            }
        }

        // Attendre la fin de l'exécution et capturer la sortie
        let output = process
            .wait_with_output()
            .map_err(|e| format!("Erreur lors de l'exécution : {}", e))?;

        // Vérifier les erreurs standard (stderr)
        if !output.stderr.is_empty() {
            return Err(String::from_utf8_lossy(&output.stderr).to_string());
        }

        // Retourner la sortie standard (stdout) en tant que String
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
  
  
  
    fn cgi_list_directory(&self, directory_path: &str, base_url: &str) -> String {
        let mut content = String::from(
            r#"
            <html>
            <head>
                <style>
                    .delete-btn { 
                        color: red;
                        margin-left: 10px;
                        cursor: pointer;
                    }
                </style>
                <script>
                    function deleteFile(filePath) {
        if (confirm('Êtes-vous sûr de vouloir supprimer ce fichier ?')) {
              // Récupérer le chemin de base depuis l'URL actuelle (par exemple, "uploads")
            const basePath = window.location.pathname.split('/')[1]; // Le premier segment après "/"
            
            // Construire l'URL de suppression dynamique
            const deleteUrl = `${window.location.origin}/${basePath}`;
        
            console.log("file url", deleteUrl);

             
            fetch(deleteUrl, {
                method: 'DELETE',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ path: filePath })
            })
            .then(response => {
                if (response.ok) {
                    // Recharger la page après une suppression réussie
                    window.location.reload();
                } else {
                    alert('Erreur lors de la suppression du fichier');
                }
            })
            .catch(error => {
                console.error('Error:', error);
                alert('Erreur lors de la suppression du fichier');
            });
        }
    }
                </script>
            </head>
            <body>
                <h1>Contenu du répertoire :</h1>
                <ul>"#,
        );

        if let Ok(entries) = fs::read_dir(directory_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                let file_name = path.file_name().unwrap_or_default().to_string_lossy();
                let relative_url = format!("{}/{}", base_url.trim_end_matches('/'), file_name);

                if path.is_dir() {
                    content.push_str(&format!(
                        "<li><a href=\"{}/\">{}/</a></li>",
                        relative_url, file_name
                    ));
                } else {
                    // Add delete button for files
                    content.push_str(&format!(
                        r#"<li>
                            <a href="{}">{}</a>
                            <span class="delete-btn" onclick="deleteFile('{}')">[Supprimer]</span>
                        </li>"#,
                        relative_url,
                        file_name,
                        path.to_string_lossy()
                    ));
                }
            }
        } else {
            content.push_str("<li>Erreur lors de la lecture du répertoire</li>");
        }

        content.push_str("</ul></body></html>");
        content
    }

    fn handle_delete(&self, request: &Request) -> Response {
        if let Some(body) = &request.body {
            match serde_json::from_slice::<DeleteRequest>(body) {
                Ok(delete_request) => {
                    // Validate the path to prevent directory traversal
                    let path = Path::new(&delete_request.path);

                    // if !path.is_absolute() || path.to_string_lossy().contains("..") {
                    //     return Response::new(400, b"Invalid file path".to_vec())
                    //         .add_header("Content-Type", "text/plain");
                    // }

                    // Try to delete the file
                    match fs::remove_file(&delete_request.path) {
                        Ok(_) => Response::new(200, b"File deleted successfully".to_vec())
                            .add_header("Content-Type", "text/plain"),
                        Err(e) => {
                            eprintln!("Error deleting file: {}", e);
                            Response::new(500, b"Failed to delete file".to_vec())
                                .add_header("Content-Type", "text/plain")
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error parsing delete request: {}", e);
                    Response::new(400, b"Invalid request format".to_vec())
                        .add_header("Content-Type", "text/plain")
                }
            }
        } else {
            Response::new(400, b"Missing request body".to_vec())
                .add_header("Content-Type", "text/plain")
        }
    }

    fn handle_upload(&self, request: &Request, limites: Option<usize>) -> Response {
        let MAX_FILE_SIZE: usize = limites.unwrap();
        println!("{} la limites du body", MAX_FILE_SIZE);
        // Parse the JSON payload from the request body
        if let Some(ref body) = request.body {
            match serde_json::from_slice::<serde_json::Value>(body) {
                Ok(json_payload) => {
                    println!("ici {:?}", json_payload);
                    // Extract file name and content from the JSON payload
                    let file_name = json_payload["fileName"].as_str();
                    let file_content = json_payload["fileContent"].as_str();

                    if let (Some(file_name), Some(file_content)) = (file_name, file_content) {
                        // Construct the file path
                        let upload_path = format!("upd1/{}", file_name);

                        // Check if the file already exists, and if so, rename it
                        let mut final_path = Path::new(&upload_path).to_path_buf();
                        let mut counter = 1;
                        let file_content_size = file_content.len();

                        // If file exists, generate a unique file name
                        while final_path.exists() {
                            // Split the file name and extension
                            let file_stem = final_path
                                .file_stem()
                                .unwrap_or_else(|| std::ffi::OsStr::new(""))
                                .to_str()
                                .unwrap_or_default();
                            let extension = final_path
                                .extension()
                                .unwrap_or_else(|| std::ffi::OsStr::new(""))
                                .to_str()
                                .unwrap_or_default();

                            // Create new file name with a number suffix
                            let new_file_name = format!("{}_{}{}", file_stem, counter, extension);

                            // Use the same directory as upload_path, but with the new file name
                            final_path = Path::new(&upload_path)
                                .parent()
                                .unwrap_or(Path::new(""))
                                .join(new_file_name);
                            counter += 1;
                        }

                        // Attempt to write the file content to the specified path
                        if let Err(e) = fs::write(&final_path, file_content) {
                            eprintln!("Error writing to file: {}", e);
                            println!("la {:?}", e);
                            return Response::new(500, b"Internal server error".to_vec());
                        }

                        if file_content_size > MAX_FILE_SIZE {
                            let error_message = format!(
                                "Fichier trop volumineux : taille maximale autorisée = {} octets",
                                MAX_FILE_SIZE
                            );
                            eprintln!("{}", error_message);
                            return Response::new(413, error_message.as_bytes().to_vec()) // Code 413 : Payload Too Large
                                .add_header("Content-Type", "text/plain");
                        }

                        // Return a success response
                        Response::new(200, b"File uploaded and saved successfully".to_vec())
                    } else {
                        // Missing file name or content in the payload
                        let error_message = "Invalid payload: Missing fileName or fileContent";
                        eprintln!("{}", error_message);
                        Response::new(400, error_message.as_bytes().to_vec())
                    }
                }
                Err(e) => {
                    // Failed to parse JSON
                    eprintln!("Error parsing JSON payload: {}", e);
                    Response::new(400, b"Invalid JSON payload".to_vec())
                }
            }
        } else {
            // Return an error if the body is missing
            let error_message = "Missing request body";
            eprintln!("{}", error_message);
            Response::new(400, error_message.as_bytes().to_vec())
        }
    }

    fn serve_file(&self, file_path: &str, client_fd: i32) -> Response {
        if Path::new(file_path).exists() {
            match fs::read(file_path) {
                Ok(content) => {
                    let mime_type = from_path(file_path).first_or_text_plain(); // Deviner le type MIME
                    Response::new(200, content)
                        .add_header("Content-Type", &mime_type.to_string())
                        .add_header("Set-Cookie", &format!("fd={}; Path=/; HttpOnly", client_fd))
                }
                Err(_) => {
                    let error_page = self.generate_error_page(500);
                    Response::new(500, error_page.into())
                }
            }
        } else {
            let error_page = self.generate_error_page(404);
            Response::new(404, error_page.into())
        }
    }
    fn generate_error_page(&self, status_code: u16) -> String {
        // Table des messages d'erreur
        let error_messages: HashMap<u16, &str> = [
            (400, "Bad Request"),
            (403, "Forbidden"),
            (404, "Page Not Found"),
            (405, "Method Not Allowed"),
            (413, "Payload Too Large"),
            (500, "Internal Server Error"),
        ]
        .iter()
        .cloned()
        .collect();

        // Obtenir le message correspondant au code d'erreur
        let status_message = error_messages
            .get(&status_code)
            .unwrap_or(&"Erreur inconnue");

        // Charger le template de la page d'erreur
        let template = fs::read_to_string("src/templates/errors/errors.html")
            .unwrap_or_else(|_| "500 Erreur interne du serveur".to_string());

        // Remplacer les placeholders dans le template
        template
            .replace("{{status_code}}", &status_code.to_string())
            .replace("{{status_message}}", status_message)
    }

    // Fonction pour obtenir le type MIME en fonction de l'extension du fichier
    fn get_content_type(path: &str) -> String {
        if path.ends_with(".html") {
            "text/html".to_string()
        } else if path.ends_with(".css") {
            "text/css".to_string()
        } else if path.ends_with(".js") {
            "application/javascript".to_string()
        } else if path.ends_with(".png") {
            "image/png".to_string()
        } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
            "image/jpeg".to_string()
        } else {
            "application/octet-stream".to_string() // Type par défaut
        }
    }
}
