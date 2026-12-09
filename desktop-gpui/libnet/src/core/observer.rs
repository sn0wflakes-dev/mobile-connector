use std::sync::Arc;

use tokio::{
    sync::broadcast::{self, error::RecvError},
    task::JoinHandle,
};

use crate::core::event::Event;

pub trait Observer: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn on_event(&self, event: &Event);
}

pub struct EventBus {
    tx: broadcast::Sender<Arc<Event>>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    pub fn publish(&self, event: Event) {
        let _ = self.tx.send(Arc::new(event));
    }

    pub fn subscribe(&self, observer: Arc<dyn Observer>) -> JoinHandle<()> {
        let mut rx = self.tx.subscribe();
        tokio::spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(event) => observer.on_event(&event),
                    Err(RecvError::Lagged(n)) => {
                        eprintln!("[bus] {} missed {n} event", observer.name());
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        })
    }
}
