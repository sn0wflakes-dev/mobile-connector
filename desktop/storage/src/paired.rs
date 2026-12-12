use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairedRecord {
    fp: String,
    name: String,
}

impl PairedRecord {
    pub fn new(fp: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            fp: fp.into(),
            name: name.into(),
        }
    }

    pub fn fp(&self) -> &str {
        &self.fp
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

pub fn load(path: &Path) -> Option<PairedRecord> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

pub fn save(path: &Path, record: &PairedRecord) -> io::Result<()> {
    fs::write(path, serde_json::to_string(record)?)
}

pub fn clear(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const SAMPLE_FP: &str = "3F:A9:0C:7B:E2:41:D8:96:5A:1E:B3:70:C4:2D:88:F1:06:9B:E5:3A:7C:D2:14:A0:6F:BB:59:E8:23:C1:4D:90";
    const NEW_FP: &str = "9A:12:4E:8C:71:B0:3D:5F:E6:29:A4:88:1B:6C:F0:53:D7:9E:2A:41:80:C5:3B:6E:19:F4:7D:02:A8:5C:E1:74";

    #[test]
    fn test_paired_record_creation_and_getters() {
        let record = PairedRecord::new(SAMPLE_FP, "My Workstation");

        assert_eq!(record.fp(), SAMPLE_FP);
        assert_eq!(record.name(), "My Workstation");
    }

    #[test]
    fn test_save_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("paired.json");

        let original = PairedRecord::new(SAMPLE_FP, "Laptop");
        save(&file_path, &original).unwrap();

        assert!(file_path.exists());

        let loaded = load(&file_path).expect("Expected Some(PairedRecord)");
        assert_eq!(loaded.fp(), original.fp());
        assert_eq!(loaded.name(), original.name());
    }

    #[test]
    fn test_save_overwrites_existing_record() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("paired.json");

        save(&file_path, &PairedRecord::new(SAMPLE_FP, "Old Device")).unwrap();
        save(&file_path, &PairedRecord::new(NEW_FP, "New Device")).unwrap();

        let loaded = load(&file_path).unwrap();
        assert_eq!(loaded.fp(), NEW_FP);
        assert_eq!(loaded.name(), "New Device");
    }

    #[test]
    fn test_load_returns_none_when_file_missing() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("nonexistent.json");

        assert!(load(&file_path).is_none());
    }

    #[test]
    fn test_load_returns_none_on_corrupt_json() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("corrupt.json");

        fs::write(&file_path, "{ not valid json ").unwrap();

        assert!(load(&file_path).is_none());
    }

    #[test]
    fn test_clear_removes_existing_file() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("paired.json");

        save(&file_path, &PairedRecord::new(SAMPLE_FP, "Phone")).unwrap();
        assert!(file_path.exists());

        clear(&file_path).unwrap();
        assert!(!file_path.exists());
    }

    #[test]
    fn test_clear_succeeds_when_file_not_found() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("missing.json");

        // Harus mengabaikan io::ErrorKind::NotFound dan mengembalikan Ok(())
        assert!(clear(&file_path).is_ok());
    }

    #[test]
    fn test_clear_returns_error_on_directory_path() {
        let dir = tempdir().unwrap();

        // Memanggil remove_file pada direktori akan gagal dengan error selain NotFound
        let result = clear(dir.path());
        assert!(result.is_err());
    }

    #[test]
    fn test_save_returns_error_on_directory_path() {
        let dir = tempdir().unwrap();
        let record = PairedRecord::new(SAMPLE_FP, "Tablet");

        let result = save(dir.path(), &record);
        assert!(result.is_err());
    }
}
