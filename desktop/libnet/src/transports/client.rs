use std::net::SocketAddr;

use futures::{SinkExt, StreamExt};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{broadcast, mpsc},
};
use tokio_util::codec::Framed;

use crate::{
    protocol::{Body, CodecError, Handshake, Packet, PacketCodec},
    transports::Inbound,
};

use crate::protocol::messages::PROTOCOL_VER;

pub async fn handle_client<S>(
    stream: S,
    peer: SocketAddr,
    tx: mpsc::Sender<Inbound>,
    mut shutdown_rx: broadcast::Receiver<()>,
) -> Result<(), CodecError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut frame = Framed::new(stream, PacketCodec::default());

    loop {
        tokio::select! {
            result = frame.next() => {
                match result {
                    Some(result) => {
                        let packet = result?;
                        if let Body::Handshake(h) = &packet.body {
                            println!("[{peer}] handshake from '{}'", h.device_name);
                            let reply = Packet::new(
                                packet.id,
                                Body::Handshake(Handshake {
                                    device_id: "".into(),
                                    device_name: "".into(),
                                    protocol_version: PROTOCOL_VER,
                                }),
                            );
                            frame.send(reply).await?;
                        }
                        if tx.send(Inbound {peer, packet}).await.is_err() {
                            break;
                        }
                    }
                    None => {
                        println!("[{peer}] client disconected");
                        break;
                    }
                }
            }

            _ = shutdown_rx.recv() => {
                    println!("Shutting down connection {}", peer);
                    return Ok(());
                }
        }
    }

    Ok(())
}
