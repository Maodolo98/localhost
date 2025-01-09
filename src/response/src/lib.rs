pub mod response;
pub struct Response {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,  // Utilisation de Vec<u8> pour gérer les fichiers binaires

}

impl Response {
    pub fn new(status_code: u16, body: Vec<u8>) -> Response {
        let mut headers = vec![("Content-Type".to_string(), body.len().to_string())];
        headers.push(("Content-Length".to_string(), body.len().to_string()));

        Response {
            status_code,
            headers,
            body,
        }
    }
    pub fn to_http(&self) -> Vec<u8> {
        let status_line = format!("HTTP/1.1 {} {}\r\n", self.status_code, self.status_text());
        let headers: String = self
            .headers
            .iter()
            .map(|(k, v)| format!("{}: {}\r\n", k, v))
            .collect();
        let mut response = Vec::new();
        response.extend_from_slice(status_line.as_bytes());
        response.extend_from_slice(headers.as_bytes());
        response.extend_from_slice(b"\r\n");
        response.extend_from_slice(&self.body); // Inclure le contenu binaire du fichier
        response
    }
    fn status_text(&self) -> &str {
        match self.status_code {
            200 => "OK",
            400 => "Bad Request",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            413 => "Payload Too Large",
            500 => "Internal Server Error",
            _ => "Unknown",
        }
    }

    // Ajoute une méthode pour définir un en-tête
    pub fn add_header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }
}