pub mod request;

use std::collections::HashMap;
use std::str;

pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

impl Request {
    pub fn parse(buffer: &[u8]) -> Option<Request> {
        let request = str::from_utf8(buffer).ok()?;
        let mut lines = request.lines();

        // Lire la première ligne de la requête
        let first_line = lines.next()?;
        let mut parts = first_line.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();

        // Lire les en-têtes
        let mut headers = HashMap::new();
        while let Some(line) = lines.next() {
            if line.is_empty() {
                break;
            }
            let mut header_parts = line.splitn(2, ':');
            if let (Some(name), Some(value)) = (header_parts.next(), header_parts.next()) {
                headers.insert(name.trim().to_string(), value.trim().to_string());
            }
        }

        // Lire le corps (si présent)
        let body = lines.next().map(|line| line.to_string());

        Some(Request {
            method,
            path,
            headers,
            body,
        })
    }
}
