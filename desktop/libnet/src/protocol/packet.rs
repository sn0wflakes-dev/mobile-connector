use serde::{Deserialize, Serialize};

use super::messages::{Handshake, Notification, Slider};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "body", rename_all = "camelCase")]
pub enum Body {
    Handshake(Handshake),
    Notification(Notification),
    Slider(Slider),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub id: u64,
    #[serde(flatten)]
    pub body: Body,
}

impl Packet {
    pub fn new(id: u64, body: Body) -> Self {
        Self { id, body }
    }
}
