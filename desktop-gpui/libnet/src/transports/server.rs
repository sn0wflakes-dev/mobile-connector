use std::{net::SocketAddr, path::Path, time::Duration};

use tokio::{
    net::TcpListener,
    signal,
    sync::{broadcast, mpsc},
};

use crate::{
    config::config::Config,
    transports::{Inbound, client, tls::build_acceptor},
};

pub async fn run(addr: SocketAddr, tx: mpsc::Sender<Inbound>) -> anyhow::Result<()> {
    let cfg = Config::load("tls.conf")
        .await
        .expect("[server] failed to load tls config");

    let (shutdown_tx, _) = broadcast::channel(1);
    let listener = TcpListener::bind(addr).await?;
    let acceptor = build_acceptor(
        Path::new(&cfg.tls.ca),
        Path::new(&cfg.tls.cert),
        Path::new(&cfg.tls.key),
    )?;

    println!(
        "[tcp server] listened on port {}",
        listener.local_addr().unwrap().port()
    );

    loop {
        tokio::select! {
            result = listener.accept() => {
                let (stream, peer) = result?;
                println!("[server] new connection from {peer}");

                let tx = tx.clone();
                let acceptor = acceptor.clone();
                let shutdown_rx = shutdown_tx.subscribe();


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

                    if let Err(e) = client::handle_client(tls, peer, tx, shutdown_rx).await {
                        eprintln!("[{peer}] error: {e}");
                    }
                });
            }

            _ = signal::ctrl_c() => {
                println!("Recieved shutdown signal");
                let _ = shutdown_tx.send(());
                tokio::time::sleep(Duration::from_millis(500)).await;
                println!("Server shutdown complete");
                return Ok(());
            }
        }
    }
}
