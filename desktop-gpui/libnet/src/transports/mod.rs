use std::net::SocketAddr;

use crate::protocol::Packet;

pub mod client;
pub mod server;
pub mod tls;

#[derive(Debug)]
pub struct Inbound {
    pub peer: SocketAddr,
    pub packet: Packet,
}
