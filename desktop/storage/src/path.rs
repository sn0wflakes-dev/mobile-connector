use std::{
    fs,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;

#[derive(Debug, Clone)]
pub struct ApplicationPath {
    config_file: PathBuf,
    cert: PathBuf,
    key: PathBuf,
    allowed: PathBuf,
    paired: PathBuf,
}

impl ApplicationPath {
    pub fn init() -> anyhow::Result<Self> {
        let (config_dir, data_dir) = match std::env::var_os("CONNECTR_HOME") {
            Some(home) => (
                PathBuf::from(&home).join("config"),
                PathBuf::from(&home).join("data"),
            ),
            None => {
                let dirs = ProjectDirs::from("com", "snow", "Connectr")
                    .ok_or_else(|| anyhow::anyhow!("cannot determine home dir"))?;
                (
                    dirs.config_dir().to_path_buf(),
                    dirs.data_dir().to_path_buf(),
                )
            }
        };

        make_dir(&config_dir)?;
        make_dir(&data_dir)?;

        Ok(Self {
            config_file: config_dir.join("config.toml"),
            cert: data_dir.join("identity.crt"),
            key: data_dir.join("identity.key"),
            allowed: data_dir.join("allowed_devices.txt"),
            paired: data_dir.join("paired.json"),
        })
    }

    pub fn config_file(&self) -> &Path {
        &self.config_file
    }

    pub fn cert(&self) -> &Path {
        &self.cert
    }

    pub fn key(&self) -> &Path {
        &self.key
    }

    pub fn allowed(&self) -> &Path {
        &self.allowed
    }

    pub fn paired(&self) -> &Path {
        &self.paired
    }
}

fn make_dir(p: &Path) -> std::io::Result<()> {
    fs::create_dir_all(p)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(p, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};
    use tempfile::tempdir;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Serializes tests that touch `CONNECTR_HOME` and restores its previous value on drop.
    struct EnvGuard<'a> {
        _lock: MutexGuard<'a, ()>,
        prev: Option<std::ffi::OsString>,
    }

    impl<'a> EnvGuard<'a> {
        fn set_connectr_home(val: Option<&Path>) -> Self {
            let lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let prev = std::env::var_os("CONNECTR_HOME");

            #[allow(unused_unsafe)]
            unsafe {
                match val {
                    Some(path) => std::env::set_var("CONNECTR_HOME", path),
                    None => std::env::remove_var("CONNECTR_HOME"),
                }
            }

            Self { _lock: lock, prev }
        }
    }

    impl Drop for EnvGuard<'_> {
        fn drop(&mut self) {
            #[allow(unused_unsafe)]
            unsafe {
                match &self.prev {
                    Some(v) => std::env::set_var("CONNECTR_HOME", v),
                    None => std::env::remove_var("CONNECTR_HOME"),
                }
            }
        }
    }

    #[test]
    fn test_init_with_connectr_home_creates_dirs_and_returns_expected_paths() {
        let dir = tempdir().unwrap();
        let _env = EnvGuard::set_connectr_home(Some(dir.path()));

        let app_paths = ApplicationPath::init().unwrap();

        let expected_config_dir = dir.path().join("config");
        let expected_data_dir = dir.path().join("data");

        assert!(expected_config_dir.is_dir());
        assert!(expected_data_dir.is_dir());

        assert_eq!(
            app_paths.config_file(),
            expected_config_dir.join("config.toml")
        );
        assert_eq!(app_paths.cert(), expected_data_dir.join("identity.crt"));
        assert_eq!(app_paths.key(), expected_data_dir.join("identity.key"));
        assert_eq!(
            app_paths.allowed(),
            expected_data_dir.join("allowed_devices.txt")
        );
        assert_eq!(app_paths.paired(), expected_data_dir.join("paired.json"));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let config_mode = fs::metadata(&expected_config_dir)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            let data_mode = fs::metadata(&expected_data_dir)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;

            assert_eq!(config_mode, 0o700);
            assert_eq!(data_mode, 0o700);
        }
    }

    #[test]
    fn test_init_without_connectr_home_uses_project_dirs() {
        let _env = EnvGuard::set_connectr_home(None);

        let expected_dirs = ProjectDirs::from("com", "snow", "Connectr")
            .expect("ProjectDirs should resolve on test host");

        let app_paths = ApplicationPath::init().unwrap();

        assert_eq!(
            app_paths.config_file(),
            expected_dirs.config_dir().join("config.toml")
        );
        assert_eq!(
            app_paths.cert(),
            expected_dirs.data_dir().join("identity.crt")
        );
        assert_eq!(
            app_paths.key(),
            expected_dirs.data_dir().join("identity.key")
        );
        assert_eq!(
            app_paths.allowed(),
            expected_dirs.data_dir().join("allowed_devices.txt")
        );
        assert_eq!(
            app_paths.paired(),
            expected_dirs.data_dir().join("paired.json")
        );
    }

    #[test]
    fn test_init_fails_when_connectr_home_is_a_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("not_a_directory");
        fs::write(&file_path, "blocking file").unwrap();

        let _env = EnvGuard::set_connectr_home(Some(&file_path));

        let result = ApplicationPath::init();
        assert!(result.is_err());
    }

    #[test]
    fn test_make_dir_creates_nested_directories_and_is_idempotent() {
        let dir = tempdir().unwrap();
        let nested = dir.path().join("a").join("b").join("c");

        make_dir(&nested).unwrap();
        assert!(nested.is_dir());

        // Calling make_dir again on an existing directory should succeed
        make_dir(&nested).unwrap();
        assert!(nested.is_dir());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&nested).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }
    }

    #[test]
    fn test_make_dir_fails_if_path_is_existing_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("file.txt");
        fs::write(&file_path, "content").unwrap();

        assert!(make_dir(&file_path).is_err());
    }
}
