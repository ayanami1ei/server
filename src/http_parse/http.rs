use std::{fmt, str::FromStr};

use anyhow::anyhow;

use crate::http_parse::methods::Methods;

pub struct Http {
    method: Methods,
    uri: String,
    version: String,

    content: String,
}

impl FromStr for Http {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = s.to_string();

        let parts: Vec<&str> = value.split("\r\n\r\n").collect();
        let head = parts.get(0).unwrap_or(&"");
        let content = if parts.len() > 1 {
            parts[1..].join("\r\n\r\n")
        } else {
            String::new()
        };

        let mut lines = head.lines();
        let first = lines.next().unwrap_or("");
        let mut first_parts = first.split_whitespace();
        let method = first_parts.next().unwrap_or("");
        let uri = first_parts.next().unwrap_or("").to_string();
        let version = first_parts.next().unwrap_or("").to_string();

        let type_ = match method {
            "GET" => Methods::GET,
            "POST" => Methods::POST,
            x => return Err(anyhow!("unknown method of http {}", x)),
        };

        Ok(Http::new(type_, uri, version, content))
    }
}

impl Http {
    pub fn new(type_: Methods, uri: String, version: String, content: String) -> Self {
        Self {
            method: type_,
            uri,
            version,
            content,
        }
    }

    pub fn get_require_line(&self)->String{
        format!("{} {} {}", self.method, self.uri, self.version)
    }
}

impl fmt::Display for Http {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}\r\nContent-Length: {}\r\n\r\n{}",
            self.method,
            self.uri,
            self.version,
            self.content.len(),
            self.content
        )
    }
}
