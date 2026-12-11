use std::net::SocketAddr;

use crate::protocol::Packet;

pub mod client;
pub mod pair;
pub mod server;
pub mod tls;
pub mod token_enrollment;

#[derive(Debug)]
pub struct Inbound {
    pub peer: SocketAddr,
    pub packet: Packet,
}
