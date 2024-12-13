//************************************************sedia************************************************************* */
pub mod  server;
use std::{net::TcpListener, thread};
use controller::EpollController;

pub fn start_servers(address: &str, ports: &[u16]) -> std::io::Result<()> {
    let mut threads = vec![];

    for &port in ports {
        let listener = TcpListener::bind((address, port))?;
        listener.set_nonblocking(true)?;

        println!("Serveur démarré sur http://{}:{}", "localhost", port);

        let handle = thread::spawn(move || {
            let mut controller = EpollController::new().expect("Échec de la création d'EpollController");
            controller.run(listener).expect("Erreur dans le serveur");
        });

        threads.push(handle);
    }

    // Attendre la fin de tous les threads
    for handle in threads {
        handle.join().expect("Thread échoué");
    }

    Ok(())
}


//***************************************************Sedia********************************************************************* */