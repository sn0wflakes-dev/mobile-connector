use tokio::sync::{mpsc, oneshot};

use crate::transports::tls::identity::Fingerprint;

pub type PairingEvents = mpsc::UnboundedReceiver<PairingEvent>;

pub enum PairingEvent {
    Request(PairingRequest),
}

pub struct PairingRequest {
    fp: Fingerprint,
    name: String,
    decision: oneshot::Sender<bool>,
}

impl PairingRequest {
    pub fn new(fp: Fingerprint, name: &str) -> (Self, oneshot::Receiver<bool>) {
        let (decision, rx) = oneshot::channel();
        (
            Self {
                fp,
                name: normalize(name),
                decision,
            },
            rx,
        )
    }

    pub fn fp(&self) -> &Fingerprint {
        &self.fp
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn accept(self) -> bool {
        self.decision.send(true).is_ok()
    }

    pub fn reject(self) {
        let _ = self.decision.send(false);
    }
}

fn normalize(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control()).take(40).collect();
    let clean = clean.trim();

    if clean.is_empty() {
        "Unkown device".into()
    } else {
        clean.into()
    }
}
