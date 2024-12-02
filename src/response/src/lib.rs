pub mod response;
pub struct Response {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,  // Utilisation de Vec<u8> pour gérer les fichiers binaires

}

impl Response {
    pub fn new(status_code: u16, body: Vec<u8>) -> Response {
        let mut headers = vec![("Content-Type".to_string(), "text/html".to_string())];
        headers.push(("Content-Length".to_string(), body.len().to_string()));

        Response {
            status_code,
            headers,
            body,
        }
    }
    pub fn to_http(&self) -> String {
        let status_line = format!("HTTP/1.1 {} {}", self.status_code, self.status_text());
        let headers: String = self
            .headers
            .iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect::<Vec<_>>()
            .join("\r\n");
        let body = String::from_utf8_lossy(&self.body); // Convertir le body binaire en texte si possible
        format!("{}\r\n{}\r\n\r\n{}", status_line, headers, body)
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
}