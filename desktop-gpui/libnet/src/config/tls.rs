#[derive(Debug, Default)]
pub struct TlsConfig {
    pub ca: String,
    pub cert: String,
    pub key: String,
}

impl TlsConfig {
    pub fn update(&mut self, key: &str, val: &str) {
        match key {
            "tls.ca" => self.ca = val.to_string(),
            "tls.cert" => self.cert = val.to_string(),
            "tls.key" => self.key = val.to_string(),
            _ => {}
        }
    }
}
