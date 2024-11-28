use server::start_servers;
use utils::*;

fn main() {
    let config_path = "config.JSON";
    let config= match load_config(config_path) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Erreur lors du chargement du fichier de configuration : {}", e);
            return;
        }
    };

       for server in config.server {
        let address = server.server_address; 
        let ports = server.ports;
        if ports.len()==0{
            eprintln!("Erruer veuillez indiquez le(s) port(s) de demarrage");
            return;
        }

        println!("Démarrage du serveur sur {} pour les ports {:?}", address, ports);

        
        if let Err(e) = start_servers(&address, &ports) {
            eprintln!("Erreur lors du démarrage des serveurs : {}", e);
        }
    }

  
}
