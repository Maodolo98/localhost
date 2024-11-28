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

        println!("Démarrage du serveur sur {} pour les ports {:?}", address, ports);

        
        if let Err(e) = start_servers(&ports) {
            eprintln!("Erreur lors du démarrage des serveurs : {}", e);
        }
    }

  
}
