use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::{Semaphore, broadcast, mpsc},
    time::timeout,
};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

use crate::{
    transports::{
        pair::{PairingEvent, PairingRequest},
        tls::{allowlist::permit, identity::peer_fingerprint, verifier::Allowed},
    },
    utils::token::Tokens,
};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const DECISION_TIMEOUT: Duration = Duration::from_secs(150);

const MAX_CONCURRENT: usize = 8;
const MAX_REQUEST_BYTES: u64 = 256;

pub struct EnrollmentCtx {
    pub acceptor: TlsAcceptor,
    pub tokens: Arc<Tokens>,
    pub allowed: Allowed,
    pub allowed_path: PathBuf,
    pub pair_tx: mpsc::UnboundedSender<PairingEvent>,
}

pub async fn enrollment(
    listener: TcpListener,
    ctx: Arc<EnrollmentCtx>,
    mut shutdown_rx: broadcast::Receiver<()>,
) {
    let slots = Arc::new(Semaphore::new(MAX_CONCURRENT));
    loop {
        tokio::select! {
            result = listener.accept() => {
            let (tcp, peer) = match result {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("[token-enrollment] accept error: {e}");
                    continue;
                }
            };

            let Ok(permit) = slots.clone().try_acquire_owned() else {
                eprintln!("[token-enrollment] too many connection, dropping {peer}");
                continue;
            };

            let ctx = ctx.clone();
            tokio::spawn(async move {
                let _permit = permit;
                if let Err(e) = handle(tcp, &ctx).await {
                    eprintln!("[token-enrollment] {peer}: {e}");
                }
            });
            }
            _ = shutdown_rx.recv() => return,
        }
    }
}

async fn handle(tcp: TcpStream, ctx: &EnrollmentCtx) -> anyhow::Result<()> {
    let mut tls = timeout(HANDSHAKE_TIMEOUT, ctx.acceptor.accept(tcp)).await??;

    let fp = peer_fingerprint(tls.get_ref().1.peer_certificates())
        .ok_or_else(|| anyhow::anyhow!("client not sent the certificate"))?;

    let mut line = String::new();
    timeout(
        REQUEST_TIMEOUT,
        BufReader::new((&mut tls).take(MAX_REQUEST_BYTES)).read_line(&mut line),
    )
    .await??;

    let mut parts = line.trim().splitn(3, ' ');
    let command = parts.next().unwrap_or("");
    let secret = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");

    if command != "ENROLL" || !ctx.tokens.consume(secret) {
        return reply(&mut tls, false).await;
    }

    let (request, decision) = PairingRequest::new(fp, name);
    if ctx.pair_tx.send(PairingEvent::Request(request)).is_err() {
        return reply(&mut tls, false).await;
    }

    let accepted = matches!(timeout(DECISION_TIMEOUT, decision).await, Ok(Ok(true)));
    if accepted {
        permit(&ctx.allowed_path, &ctx.allowed, fp)?;
        println!("[token-enrollment] device paired");
    }
    reply(&mut tls, accepted).await
}

async fn reply(tls: &mut TlsStream<TcpStream>, ok: bool) -> anyhow::Result<()> {
    tls.write_all(if ok { b"OK\n" } else { b"ERR\n" }).await?;

    tls.shutdown().await?;
    Ok(())
}
