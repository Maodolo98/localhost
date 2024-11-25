pub  mod request;
use std::collections::HashMap;

pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: HashMap<String, String>,
}

impl Request {
    pub fn parse(buffer: &[u8]) -> Option<Self> {
        let request = String::from_utf8_lossy(buffer);
        let mut lines = request.lines();

        let start_line = lines.next()?;
        let mut parts = start_line.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();

        let headers = lines
            .take_while(|line| !line.is_empty())
            .filter_map(|line| {
                let mut parts = line.splitn(2, ": ");
                Some((parts.next()?.to_string(), parts.next()?.to_string()))
            })
            .collect();

        Some(Request { method, path, headers })
    }
}
