use std::time::Duration;

use tokio::{
    net::TcpListener,
    sync::{broadcast, mpsc},
};
use tokio_rustls::TlsAcceptor;

use crate::transports::{
    Inbound,
    client::handle_client,
    tls::{
        identity::{Fingerprint, peer_fingerprint},
        verifier::Allowed,
    },
};

pub struct ServerCtx {
    pub acceptor: TlsAcceptor,
    pub allowed: Allowed,
    pub inbound: mpsc::Sender<Inbound>,
    pub revoke: broadcast::Sender<Fingerprint>,
    pub shutdown: broadcast::Sender<()>,
}

pub async fn run(listener: TcpListener, ctx: ServerCtx) -> anyhow::Result<()> {
    let mut stop = ctx.shutdown.subscribe();

    print!(
        "[tcp server] listened on port {}",
        listener.local_addr()?.port()
    );

    loop {
        tokio::select! {
            result = listener.accept() => {
                let (stream, peer) = match result {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("[server] accept error: {e}");
                        tokio::time::sleep(Duration::from_secs(100)).await;
                        continue;
                    }
                };

                println!("[server] new connection from {peer}");

                let tx = ctx.inbound.clone();
                let acceptor = ctx.acceptor.clone();
                let allowed = ctx.allowed.clone();
                let shutdown_rx = ctx.shutdown.subscribe();
                let mut revoked = ctx.revoke.subscribe();

                tokio::spawn(async move {
                    let handshake = tokio::time::timeout(Duration::from_secs(5), acceptor.accept(stream)).await;
                    let tls = match handshake {
                        Ok(Ok(s)) => s,

                        Ok(Err(e)) => {
                            eprintln!("[{peer}] TLS rejected: {e}");
                            return;
                        },

                        Err(_) => {
                            eprintln!("[{peer}] TLS timeout");
                            return;
                        },
                    };

                    let Some(fp) = peer_fingerprint(tls.get_ref().1.peer_certificates()) else {
                        return;
                    };

                    if !allowed.read().unwrap().contains(&fp) {
                        return;
                    }

                    tokio::select! {
                        result = handle_client(tls, peer, tx, shutdown_rx) => {
                            if let Err(e) = result {
                                eprintln!("[{peer}] error: {e}");
                            }
                        }

                        _ = wait_revoked(&mut revoked, fp) => {
                                println!("[{peer}] disconnected");
                            }
                    }
                });
            }

            _ = stop.recv() => {
                println!("Server shutdown complete");
                return Ok(());
            }
        }
    }
}

async fn wait_revoked(rx: &mut broadcast::Receiver<Fingerprint>, fp: Fingerprint) {
    loop {
        match rx.recv().await {
            Ok(revoked) if revoked == fp => return,
            Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            Err(broadcast::error::RecvError::Closed) => return,
        }
    }
}
