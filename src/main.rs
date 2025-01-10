use server::start_servers;
use utils::*;
use std::sync::{Arc, Mutex};
use std::io::ErrorKind;

fn main() {
    let config_path = "config.JSON";
    let config = match load_config(config_path) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Erreur lors du chargement du fichier de configuration : {}", e);
            return;
        }
    };

    // Structure partagée pour suivre les ports utilisés
    let used_ports = Arc::new(Mutex::new(Vec::new()));

    for server in config.server {
        let address = server.server_address;
        let ports = server.ports;
        if ports.is_empty() {
            eprintln!("Erreur : veuillez indiquer le(s) port(s) de démarrage");
            return;
        }

        println!("Démarrage du serveur sur {} pour les ports {:?}", address, ports);

        for &port in &ports {
            let used_ports = Arc::clone(&used_ports);
            let address = address.clone();

            std::thread::spawn(move || {
                let mut used_ports_guard = used_ports.lock().expect("Erreur lors du verrouillage de used_ports");

                if used_ports_guard.contains(&port) {
                    eprintln!("Erreur : Le port {} est déjà utilisé", port);
                    return;
                }

                // Ajout du port à la liste des ports utilisés
                used_ports_guard.push(port);

                // Démarrage du serveur
                drop(used_ports_guard); // Libérer le verrou avant de démarrer le serveur
                match start_servers(&address, &[port]) {
                    Ok(()) => {
                        println!("Serveur démarré sur http://{}:{}", address, port);
                    }
                    Err(e) => {
                        if e.kind() == ErrorKind::PermissionDenied {
                            eprintln!("Erreur : Permission refusée pour démarrer le serveur sur le port {}. Assurez-vous que vous avez les privilèges nécessaires.", port);
                        } else {
                            eprintln!("Erreur lors du démarrage du serveur sur le port {} : {}", port, e);
                        }
                    }
                }

                // Retirer le port de la liste une fois le serveur arrêté
                let mut used_ports_guard = used_ports.lock().expect("Erreur lors du verrouillage de used_ports");
                used_ports_guard.retain(|&p| p != port);
            });
        }
    }

    // Garder le programme principal actif
    loop {
        std::thread::park();
    }
}
