use gpui_kit::Global;
use libnet::NetHandler;

pub struct Net(NetHandler);

impl Net {
    pub fn new(handler: NetHandler) -> Self {
        Self(handler)
    }

    pub fn handler(&self) -> &NetHandler {
        &self.0
    }
}

impl Global for Net {}
