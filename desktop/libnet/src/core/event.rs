use std::net::SocketAddr;

use crate::protocol::{Body, Notification, Packet, Slider};

#[derive(Debug, Clone)]
pub enum Event {
    DeviceConnected {
        peer: SocketAddr,
        device_id: String,
        device_name: String,
    },
    NotificationReceived {
        peer: SocketAddr,
        notification: Notification,
    },
    SliderAction {
        peer: SocketAddr,
        action: Slider,
    },
}

impl Event {
    pub fn from_packet(peer: SocketAddr, packet: Packet) -> Event {
        match packet.body {
            Body::Handshake(device) => Event::DeviceConnected {
                peer,
                device_id: device.device_id,
                device_name: device.device_name,
            },
            Body::Notification(notification) => Event::NotificationReceived { peer, notification },
            Body::Slider(action) => Event::SliderAction { peer, action },
        }
    }
}
