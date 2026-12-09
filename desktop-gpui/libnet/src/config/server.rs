#[derive(Debug, Default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl ServerConfig {
    pub fn update(&mut self, key: &str, val: &str) {
        match key {
            "server.host" => self.host = val.to_string(),
            "server.port" => self.port = val.parse().unwrap_or(8080),
            _ => {}
        }
    }
}
