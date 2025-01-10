//************************************************sedia************************************************************* */
pub mod  server;
use std::{io, net::TcpListener, thread};
use controller::EpollController;

pub fn start_servers(address: &str, ports: &[u16]) -> io::Result<()> {
    let mut threads = vec![];

    for &port in ports {
        // Chaque serveur se lie à une adresse et un port uniques
        let listener = TcpListener::bind((address, port))?;
        listener.set_nonblocking(true)?;

        println!("Serveur démarré sur http://{}:{}", address, port);

        let handle = thread::spawn(move || {
            let mut controller = EpollController::new().expect("Échec de la création d'EpollController");
            controller.run(listener).expect("Erreur dans le serveur");
        });

        threads.push(handle);
    }

    // Attendre la fin de tous les threads
    for handle in threads {
        handle.join().expect("Le thread a échoué");
    }

    Ok(())
}


//***************************************************Sedia********************************************************************* */