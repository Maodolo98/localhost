use std::env;

use server::start_servers;
use utils::*;

fn main() {
    // let ports = vec![8080, 8081]; 
  
    // server::start_servers(&ports)?;

    // Ok(())
    let current_dir = env::current_dir().expect("Failed to get current directory");
    println!("Répertoire courant: {}", current_dir.display());


    let config_path = "config.JSON";
    match load_config(config_path) {
        Ok(config) => {
            println!("Configuration chargée : {:?}", config);
            // Passez les paramètres à votre serveur
        }
        Err(e) => {
            eprintln!("Erreur lors du chargement du fichier de configuration : {}", e);
        }
    }
}
