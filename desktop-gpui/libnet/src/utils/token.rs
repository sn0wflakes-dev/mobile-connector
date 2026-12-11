use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use rand::{TryRng, rngs::SysRng};

use crate::transports::tls::identity::{Fingerprint, to_hex};

#[derive(Default)]
pub struct Tokens(Mutex<HashMap<String, Instant>>);

impl Tokens {
    pub fn build(&self, fp: &Fingerprint, ttl: Duration) -> String {
        let mut b = [0u8; 16];
        SysRng.try_fill_bytes(&mut b);

        let secret: String = b.iter().map(|x| format!("{x:02x}")).collect();
        self.0
            .lock()
            .unwrap()
            .insert(secret.clone(), Instant::now() + ttl);
        format!("{}.{}", to_hex(fp), secret)
    }

    pub fn consume(&self, secret: &str) -> bool {
        let mut m = self.0.lock().unwrap();
        m.retain(|_, exp| *exp > Instant::now());
        m.remove(secret).is_some()
    }
}
