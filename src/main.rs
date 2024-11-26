use server::start_servers;

fn main() -> std::io::Result<()> {
    let ports = vec![8080, 8081]; // Vous pouvez ajouter plus de ports si nécessaire

    // Appeler la fonction de démarrage des serveurs
    server::start_servers(&ports)?;

    Ok(())
}
