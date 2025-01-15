pub mod request;

use std::collections::HashMap;
use std::str;

pub struct Request {
    pub method: String,
    pub path: String,

    pub headers: HashMap<String, String>,
    pub body: Option<Vec<u8>>,
}
impl Request {
    pub fn body_len(&self) -> usize {
        self.body.as_ref().map_or(0, |b| b.len())
    }
    pub fn parse(buffer: &[u8]) -> Option<Request> {
        // Convertir le buffer en chaîne UTF-8
        let request = str::from_utf8(buffer).ok()?;
        let mut lines = request.lines();

        // Lire la première ligne de la requête
        let first_line = lines.next()?;
        let mut parts = first_line.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();

        // Valider la méthode HTTP (facultatif)
        if !["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS"].contains(&method.as_str()) {
            eprintln!("Méthode HTTP non supportée : {}", method);
            return None;
        }

        // Lire les en-têtes
        let mut headers = HashMap::new();
        for line in &mut lines {
            if line.is_empty() {
                break; // Fin des en-têtes
            }
            if let Some((name, value)) = line.split_once(':') {
                headers.insert(name.trim().to_string(), value.trim().to_string());
            }
        }

        // Lire le corps de la requête (s'il y en a un)
        let body: Vec<u8> = lines.collect::<Vec<_>>().join("\n").into_bytes();

        Some(Request {
            method,
            path,
            headers,
            body: if body.is_empty() { None } else { Some(body) },
        })
    }
}
