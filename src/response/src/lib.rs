pub mod response;
pub struct Response {
    pub status_code: u16,
    pub body: String,
}

impl Response {
    pub fn new(status_code: u16, body: &str) -> Self {
        Response {
            status_code,
            body: body.to_string(),
        }
    }

    pub fn to_http(&self) -> String {
        format!(
            "HTTP/1.1 {} OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
            self.status_code,
            self.body.len(),
            self.body
        )
    }
}
