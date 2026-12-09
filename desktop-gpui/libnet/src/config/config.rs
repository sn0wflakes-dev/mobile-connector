use std::{io::Result, path::Path};

use crate::config::{server, tls};
use tokio::{
    fs::File,
    io::{AsyncBufReadExt, BufReader},
};

#[derive(Debug, Default)]
pub struct Config {
    pub server: server::ServerConfig,
    pub tls: tls::TlsConfig,
}

impl Config {
    pub async fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let mut config = Config::default();

        let file = File::open(path).await?;
        let mut reader = BufReader::new(file);
        let mut line = String::new();

        while reader.read_line(&mut line).await? > 0 {
            let trimmed = line.trim();

            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                if let Some((key, value)) = trimmed.split_once('=') {
                    let key = key.trim();
                    let value = value.trim();

                    if key.starts_with("server.") {
                        config.server.update(key, value);
                    } else if key.starts_with("tls.") {
                        config.tls.update(key, value);
                    }
                }
            }

            line.clear();
        }

        Ok(config)
    }
}
