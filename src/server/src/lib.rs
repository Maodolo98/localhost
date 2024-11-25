//************************************************sedia************************************************************* */
pub mod  server;
use std::net::TcpListener;
use controller::EpollController;

pub fn start_server() -> std::io::Result<()> {
    
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    
    listener.set_nonblocking(true)?;


    println!("Serveur démarré sur http://127.0.0.1:8080");

    // Déléguer la gestion des événements au contrôleur
    let mut epoll_controller = EpollController::new()?;
    epoll_controller.run(listener)
}

//***************************************************Sedia********************************************************************* */