use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Response {
    pub status_code: u16,
    pub status_text: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(status_code: u16, status_text: &str) -> Self {
        let mut headers = HashMap::new();
        headers.insert("server".to_string(), "Feather/0.1.0".to_string());
        headers.insert("content-length".to_string(), "0".to_string());
        
        Response {
            status_code,
            status_text: status_text.to_string(),
            headers,
            body: Vec::new(),
        }
    }

    pub fn ok() -> Self {
        Self::new(200, "OK")
    }

    pub fn text<S: Into<String>>(body: S) -> Self {
        let mut res = Self::ok();
        res.set_header("Content-Type", "text/plain; charset=utf-8");
        res.set_body(body.into().into_bytes());
        res
    }

    pub fn html<S: Into<String>>(body: S) -> Self {
        let mut res = Self::ok();
        res.set_header("Content-Type", "text/html; charset=utf-8");
        res.set_body(body.into().into_bytes());
        res
    }

    pub fn json<T: serde::Serialize>(val: &T) -> Result<Self, serde_json::Error> {
        let body = serde_json::to_vec(val)?;
        let mut res = Self::ok();
        res.set_header("Content-Type", "application/json");
        res.set_body(body);
        Ok(res)
    }

    pub fn status(mut self, code: u16, text: &str) -> Self {
        self.status_code = code;
        self.status_text = text.to_string();
        self
    }

    pub fn set_header(&mut self, name: &str, value: &str) {
        self.headers.insert(name.to_lowercase(), value.to_string());
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.set_header(name, value);
        self
    }

    pub fn set_body(&mut self, body: Vec<u8>) {
        self.set_header("content-length", &body.len().to_string());
        self.body = body;
    }

    pub fn body(mut self, body: Vec<u8>) -> Self {
        self.set_body(body);
        self
    }

    pub async fn file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, std::io::Error> {
        let mime_type = path.as_ref().extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| match ext {
                "html" => "text/html",
                "css" => "text/css",
                "js" => "application/javascript",
                "json" => "application/json",
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                _ => "application/octet-stream",
            })
            .unwrap_or("application/octet-stream");
        let file_content = tokio::fs::read(path).await?;
        Ok(Response::ok().header("Content-Type", mime_type.as_ref()).body(file_content))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let estimated_size = 32 + self.headers.len() * 48 + 2 + self.body.len();
        let mut response_bytes = Vec::with_capacity(estimated_size);

        use std::io::Write;
        let _ = write!(
            &mut response_bytes,
            "HTTP/1.1 {} {}\r\n",
            self.status_code,
            self.status_text
        );
        for (k, v) in &self.headers {
            let _ = write!(&mut response_bytes, "{k}: {v}\r\n");
        }
        let _ = response_bytes.write_all(b"\r\n");
        let _ = response_bytes.write_all(&self.body);

        response_bytes
    }
}
