use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::Path,
    sync::{Arc, RwLock},
};

use crate::transports::tls::{
    TlsError,
    identity::{Fingerprint, from_hex, to_hex},
};

pub type Allowed = Arc<RwLock<HashSet<Fingerprint>>>;

pub fn load_allowed_client(path: &Path) -> Result<Allowed, TlsError> {
    let mut set = HashSet::new();
    if path.exists() {
        for line in fs::read_to_string(path)?
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            match from_hex(line) {
                Ok(fp) => {
                    set.insert(fp);
                }
                Err(_) => eprintln!("[tls] skipping invalid fingerprint in {}", path.display()),
            }
        }
    }

    Ok(Arc::new(RwLock::new(set)))
}

pub fn save_all(path: &Path, allowed: &Allowed) -> io::Result<()> {
    let list = allowed.read().unwrap_or_else(|e| e.into_inner());
    write_set(path, &list)
}

pub fn permit(path: &Path, allowed: &Allowed, fp: Fingerprint) -> io::Result<()> {
    let mut list = allowed.write().unwrap_or_else(|e| e.into_inner());
    list.insert(fp);
    write_set(path, &list)
}

pub fn forget(path: &Path, allowed: &Allowed, fp: &Fingerprint) -> io::Result<()> {
    let mut list = allowed.write().unwrap_or_else(|e| e.into_inner());
    list.remove(fp);
    write_set(path, &list)
}

fn write_set(path: &Path, set: &HashSet<Fingerprint>) -> io::Result<()> {
    let body: String = set.iter().map(|f| to_hex(f) + "\n").collect();
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body)?;
    fs::rename(&tmp, path)
}

pub fn presist(path: &Path, fp: &Fingerprint) -> std::io::Result<()> {
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;

    writeln!(f, "{}", to_hex(fp))
}
