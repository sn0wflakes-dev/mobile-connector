use std::{fs, net::SocketAddr, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    listen_addr: String,
    enroll_addr: String,
    public_enroll_addr: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            listen_addr: "0.0.0.0:8443".into(),
            enroll_addr: "0.0.0.0:8444".into(),
            public_enroll_addr: "127.0.0.1:8444".into(),
        }
    }
}

impl Config {
    pub fn load_or_create(path: &Path) -> anyhow::Result<Self> {
        if path.exists() {
            return Ok(toml::from_str(&fs::read_to_string(path)?)?);
        }

        let cfg = Self::default();
        fs::write(path, toml::to_string(&cfg)?)?;
        Ok(cfg)
    }

    pub fn listen_addr(&self) -> anyhow::Result<SocketAddr> {
        Ok(self.listen_addr.parse()?)
    }

    pub fn enroll_addr(&self) -> anyhow::Result<SocketAddr> {
        Ok(self.enroll_addr.parse()?)
    }

    pub fn public_enroll_addr(&self) -> &str {
        &self.public_enroll_addr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let cfg = Config::default();

        assert_eq!(
            cfg.listen_addr().unwrap(),
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 8443)
        );
        assert_eq!(
            cfg.enroll_addr().unwrap(),
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 8444)
        );
        assert_eq!(cfg.public_enroll_addr(), "127.0.0.1:8444");
    }

    #[test]
    fn test_load_or_create_creates_default_when_missing() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("config.toml");

        assert!(!file_path.exists());

        let cfg = Config::load_or_create(&file_path).unwrap();

        assert!(file_path.exists());
        assert_eq!(cfg.listen_addr().unwrap().port(), 8443);
        assert_eq!(cfg.enroll_addr().unwrap().port(), 8444);
        assert_eq!(cfg.public_enroll_addr(), "127.0.0.1:8444");
    }

    #[test]
    fn test_load_or_create_reads_existing_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("config.toml");

        let custom_toml = r#"
            listen_addr = "127.0.0.1:9000"
            enroll_addr = "127.0.0.1:9001"
            public_enroll_addr = "example.com:9001"
        "#;
        fs::write(&file_path, custom_toml).unwrap();

        let cfg = Config::load_or_create(&file_path).unwrap();

        assert_eq!(
            cfg.listen_addr().unwrap(),
            "127.0.0.1:9000".parse::<SocketAddr>().unwrap()
        );
        assert_eq!(
            cfg.enroll_addr().unwrap(),
            "127.0.0.1:9001".parse::<SocketAddr>().unwrap()
        );
        assert_eq!(cfg.public_enroll_addr(), "example.com:9001");
    }

    #[test]
    fn test_load_partial_toml_uses_defaults() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("config.toml");

        // Because #[serde(default)] is on Config, missing fields should fall back to Default
        let partial_toml = r#"
            listen_addr = "192.168.1.1:8080"
        "#;
        fs::write(&file_path, partial_toml).unwrap();

        let cfg = Config::load_or_create(&file_path).unwrap();

        assert_eq!(
            cfg.listen_addr().unwrap(),
            "192.168.1.1:8080".parse::<SocketAddr>().unwrap()
        );
        // Should retain default values
        assert_eq!(
            cfg.enroll_addr().unwrap(),
            "0.0.0.0:8444".parse::<SocketAddr>().unwrap()
        );
        assert_eq!(cfg.public_enroll_addr(), "127.0.0.1:8444");
    }

    #[test]
    fn test_load_invalid_toml_returns_error() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("config.toml");

        fs::write(&file_path, "this is not valid = [ toml").unwrap();

        let result = Config::load_or_create(&file_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_socket_addrs_return_error() {
        let cfg = Config {
            listen_addr: "not_an_ip:8443".into(),
            enroll_addr: "0.0.0.0:99999".into(), // Invalid port
            public_enroll_addr: "localhost".into(),
        };

        assert!(cfg.listen_addr().is_err());
        assert!(cfg.enroll_addr().is_err());
    }

    #[test]
    fn test_load_or_create_unwritable_path_returns_error() {
        let dir = tempdir().unwrap();
        // Pointing to a directory instead of a file causes fs::write / fs::read_to_string to fail
        let result = Config::load_or_create(dir.path());
        assert!(result.is_err());
    }
}
