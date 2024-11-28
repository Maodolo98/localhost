pub mod config;
use std::fs::{self, File};
use std::io;

use config::Config;

use crate::config::ServerConfig;

pub fn load_config(path: &str) -> Result<Config, io::Error> {
    let file = fs::File::open(path)?;
    let config: Config = serde_json::from_reader(file)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok(config)
}


pub fn get_mime_type(path: &str) -> &str {
    match path.split('.').last() {
        Some("html") => "text/html",
        Some("css") => "text/css",
        Some("js") => "application/javascript",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        _ => "application/octet-stream",
    }
}
