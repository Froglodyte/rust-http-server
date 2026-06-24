use std::collections::HashMap;
use std::str::FromStr;
use tokio::io::AsyncReadExt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Method {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
    OPTIONS,
    HEAD,
    UNKNOWN(String),
}

impl FromStr for Method {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_uppercase().as_str() {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "DELETE" => Method::DELETE,
            "PATCH" => Method::PATCH,
            "OPTIONS" => Method::OPTIONS,
            "HEAD" => Method::HEAD,
            other => Method::UNKNOWN(other.to_string()),
        })
    }
}

impl Method {
    pub fn as_str(&self) -> &str {
        match self {
            Method::GET => "GET",
            Method::POST => "POST",
            Method::PUT => "PUT",
            Method::DELETE => "DELETE",
            Method::PATCH => "PATCH",
            Method::OPTIONS => "OPTIONS",
            Method::HEAD => "HEAD",
            Method::UNKNOWN(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub params: HashMap<String, String>,
}

impl Request {
    pub async fn parse<R>(reader: &mut R) -> Result<Self, std::io::Error>
    where
        R: tokio::io::AsyncBufReadExt + Unpin,
    {
        let mut request_line = String::new();
        if reader.read_line(&mut request_line).await? == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Empty request",
            ));
        }

        // Parse the method, full path, and HTTP version
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() < 3 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Invalid request line",
            ));
        }

        let method = Method::from_str(parts[0]).unwrap_or(Method::UNKNOWN(parts[0].to_string()));
        let (path, query) = parse_path_and_query(parts[1]);
        let http_version = parts[2];

        let mut headers = HashMap::new();
        let mut line = String::new();
        loop {
            line.clear();
            if reader.read_line(&mut line).await? == 0 {
                break;
            }
            let trimmed = line.trim_end();
            if trimmed.is_empty() {
                break;
            }

            // Parse headers into hashmap
            if let Some((key, value)) = trimmed.split_once(':') {
                headers.insert(
                    key.trim().to_lowercase(),
                    value.trim().to_string(),
                );
            }
        }

        if http_version != "HTTP/1.1" && http_version != "HTTP/1.0" {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unsupported HTTP version",
            ));
        }

        let mut body = Vec::new();
        if let Some(content_len) = headers.get("content-length") {
            if let Ok(len) = content_len.parse::<usize>() {
                body.resize(len, 0);
                reader.read_exact(&mut body).await?;
            }
        }

        // NOTE: params will be filled in by router.rs
        Ok(Request {
            method,
            path,
            query,
            headers,
            body,
            params: HashMap::new(),
        })
    }

    pub fn json<'a, T>(&'a self) -> Result<T, serde_json::Error>
    where
        T: serde::Deserialize<'a>,
    {
        serde_json::from_slice(&self.body)
    }

    pub fn body_as_str(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.body)
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(|s| s.as_str())
    }

    pub fn query_param(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(|s| s.as_str())
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(&name.to_lowercase()).map(|s| s.as_str())
    }
}

fn parse_path_and_query(full_path: &str) -> (String, HashMap<String, String>) {
    if !full_path.contains('?') {
        return (percent_decode(full_path, false), HashMap::new());
    }

    let parts = full_path.splitn(2, '?').collect::<Vec<&str>>();
    let path = percent_decode(parts[0], false);
    let query = parts.get(1).map_or(HashMap::new(), |q| {
        q.split('&')
            .filter_map(|pair| {
                let mut kv = pair.splitn(2, '=');
                let key = percent_decode(kv.next()?, true);
                let value = percent_decode(kv.next().unwrap_or(""), true);
                Some((key, value))
            }).collect()
    });
    (path, query)
}

fn percent_decode(s: &str, decode_plus: bool) -> String {
    if !s.contains('%') && (!decode_plus || !s.contains('+')) {
        return s.to_string();
    }

    let mut bytes = Vec::new();
    let s_bytes = s.as_bytes();
    let mut i = 0;
    while i < s_bytes.len() {
        if s_bytes[i] == b'%' && i + 2 < s_bytes.len() {
            let hex = &s_bytes[i + 1..i + 3];
            if let Ok(hex_str) = std::str::from_utf8(hex) {
                if let Ok(byte) = u8::from_str_radix(hex_str, 16) {
                    bytes.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        if decode_plus && s_bytes[i] == b'+' {
            bytes.push(b' ');
        } else {
            bytes.push(s_bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
