use std::path::PathBuf;

use gpui_kit::{AsyncApp, Context, EventEmitter, Task};
use libnet::{Fingerprint, PairingEvent, PairingEvents, PairingRequest, from_hex, to_hex};
use storage::paired::{self, PairedRecord};

use crate::net::Net;

#[derive(Debug, Clone)]
pub struct Device {
    fp: Fingerprint,
    name: String,
}

impl Device {
    pub fn new(fp: Fingerprint, name: impl Into<String>) -> Self {
        Self {
            fp,
            name: name.into(),
        }
    }

    pub fn fp(&self) -> &Fingerprint {
        &self.fp
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

// S = Session, Evt = Event
#[derive(Debug, Clone)]
pub enum SessionEvent {
    SPairRequestEvt,
    SPairEvt,
    SUnpairEvt,
}

pub struct Session {
    device: Option<Device>,
    pending: Option<PairingRequest>,
    paired_file: PathBuf,
    _push: Task<()>,
}

impl EventEmitter<SessionEvent> for Session {}

impl Session {
    pub fn new(paired_file: PathBuf, mut events: PairingEvents, cx: &mut Context<Self>) -> Self {
        let device = paired::load(&paired_file).and_then(|record| {
            let fp = from_hex(record.fp()).ok()?;
            cx.global::<Net>()
                .handler()
                .is_allowed(&fp)
                .then(|| Device::new(fp, record.name()))
        });

        let push = cx.spawn(async move |this, cx: &mut AsyncApp| {
            while let Some(event) = events.recv().await {
                if this
                    .update(cx, |session, cx| session.on_event(event, cx))
                    .is_err()
                {
                    break;
                };
            }
        });

        Self {
            device,
            pending: None,
            paired_file,
            _push: push,
        }
    }

    pub fn device(&self) -> Option<&Device> {
        self.device.as_ref()
    }

    pub fn pending(&self) -> Option<&PairingRequest> {
        self.pending.as_ref()
    }

    fn on_event(&mut self, event: PairingEvent, cx: &mut Context<Self>) {
        match event {
            PairingEvent::Request(request) => {
                if self.device.is_some() || self.pending.is_some() {
                    request.reject();
                    return;
                }

                self.pending = Some(request);
                cx.emit(SessionEvent::SPairRequestEvt);
                cx.notify();
            }
        }
    }

    pub fn accept(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.pending.take() else {
            return;
        };
        let device = Device::new(*request.fp(), request.name());

        if request.accept() {
            let record = PairedRecord::new(to_hex(device.fp()), device.name());
            if let Err(e) = paired::save(&self.paired_file, &record) {
                eprintln!("[session] failed to save pair activity, error: {e}");
            }
            self.device = Some(device);
            cx.emit(SessionEvent::SPairEvt);
        }
        cx.notify();
    }

    pub fn reject(&mut self, cx: &mut Context<Self>) {
        if let Some(request) = self.pending.take() {
            request.reject();
            cx.notify();
        }
    }

    pub fn unpair(&mut self, cx: &mut Context<Self>) {
        let Some(device) = self.device.take() else {
            return;
        };
        cx.global::<Net>().handler().revoke(device.fp());
        if let Err(e) = paired::clear(&self.paired_file) {
            eprintln!("[session] failed to clear pair activity, error: {e}");
        }
        cx.emit(SessionEvent::SUnpairEvt);
        cx.notify();
    }
}
