pub mod response;
pub struct Response {
    pub status_code: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    pub fn new(status_code: u16, body: String) -> Response {
        let mut headers = vec![("Content-Type".to_string(), "text/html".to_string())];
        // Convertir Option<String> en String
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
        let body = self.body.clone();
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