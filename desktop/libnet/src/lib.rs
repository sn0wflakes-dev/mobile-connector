mod config;
mod core;
mod net;
mod protocol;
mod service;
mod transports;
mod utils;

pub use net::{NetConfig, NetHandler, PAIRING_CODE_TTL, spawn};
pub use transports::{
    pair::PairingEvent, pair::PairingEvents, pair::PairingRequest, tls::identity::Fingerprint,
    tls::identity::from_hex, tls::identity::short, tls::identity::to_hex,
};

#[cfg(test)]
mod test {
    use std::{net::SocketAddr, path::PathBuf, time::Duration};

    use futures::{SinkExt, StreamExt};
    use tokio::{
        io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
        net::TcpStream,
        time::timeout,
    };
    use tokio_rustls::rustls::pki_types::ServerName;
    use tokio_util::codec::Framed;

    use crate::{
        net::{NetConfig, spawn},
        protocol::{Body, Handshake, Packet, PacketCodec, messages::PROTOCOL_VER},
        transports::{
            pair::PairingEvent,
            tls::{
                identity::{Fingerprint, ensure_identity, from_hex},
                tls::build_connector,
            },
        },
    };

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("connectr-{tag}-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();

        dir
    }

    fn server_config(dir: &PathBuf) -> NetConfig {
        NetConfig::new(
            dir.join("s.crt"),
            dir.join("s.key"),
            dir.join("allowed.txt"),
        )
        .with_listen_addr(([127, 0, 0, 1], 0).into())
        .with_enroll_addr(([127, 0, 0, 1], 0).into())
        .with_default_service(false)
    }

    fn parse_uri(uri: &str) -> (String, Fingerprint) {
        let token = uri.split("token=").nth(1).unwrap();
        let (fp, secret) = token.split_once('.').unwrap();
        (secret.to_string(), from_hex(fp).unwrap())
    }

    async fn enroll(conn: &tokio_rustls::TlsConnector, addr: SocketAddr, line: &str) -> String {
        let tcp = TcpStream::connect(addr).await.unwrap();
        let mut tls = conn
            .connect(
                tokio_rustls::rustls::pki_types::ServerName::try_from("localhost").unwrap(),
                tcp,
            )
            .await
            .unwrap();
        tls.write_all(line.as_bytes()).await.unwrap();
        let mut reply = String::new();
        BufReader::new(&mut tls)
            .read_line(&mut reply)
            .await
            .unwrap();
        reply.trim().to_string()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn pair_conn_and_revoke() {
        let dir = temp_dir("pair");
        let (net, mut events) = spawn(server_config(&dir)).unwrap();

        let (secret, server_fp) = parse_uri(&net.pairing_uri());
        assert_eq!(&server_fp, net.fingerprint());

        let (ccert, ckey) = (dir.join("c.crt"), dir.join("c.key"));
        let client_fp = ensure_identity(&ccert, &ckey, "phone").unwrap();
        let connector = build_connector(&ccert, &ckey, server_fp).unwrap();

        assert!(!net.is_allowed(&client_fp));

        let enroll_addr = net.enroll_addr();
        let task = {
            let connector = connector.clone();
            let line = format!("ENROLL {secret} Pixel 8\n");
            tokio::spawn(async move { enroll(&connector, enroll_addr, &line).await })
        };

        let PairingEvent::Request(request) = timeout(Duration::from_secs(5), events.recv())
            .await
            .unwrap()
            .unwrap();

        assert_eq!(request.name(), "Pixel 8");
        assert_eq!(request.fp(), &client_fp);
        assert!(request.accept());
        assert_eq!(task.await.unwrap(), "OK");
        assert!(net.is_allowed(&client_fp));

        // Ensure the token is single use
        assert_eq!(
            enroll(&connector, enroll_addr, &format!("ENROLL {secret} Again\n")).await,
            "ERR"
        );

        // Ensure the device connects to the main port over mTLS and make handshake
        let tcp = TcpStream::connect(net.listen_addr()).await.unwrap();
        let tls = connector
            .connect(ServerName::try_from("localhost").unwrap(), tcp)
            .await
            .unwrap();
        let mut frame = Framed::new(tls, PacketCodec::default());

        frame
            .send(Packet::new(
                1,
                crate::protocol::Body::Handshake(Handshake {
                    device_id: "pixel".into(),
                    device_name: "Pixel 8".into(),
                    protocol_version: PROTOCOL_VER,
                }),
            ))
            .await
            .unwrap();

        let res = timeout(Duration::from_secs(5), frame.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(matches!(res.body, Body::Handshake(_)));

        // Make sure for unpair events
        net.revoke(&client_fp);
        let closed = timeout(Duration::from_secs(5), frame.next()).await.unwrap();
        assert!(closed.is_none() || closed.unwrap().is_err());

        // Refuse new connection, the reject cam from tls 1.3
        let tcp = TcpStream::connect(net.listen_addr()).await.unwrap();
        if let Ok(mut tls) = connector
            .connect(ServerName::try_from("localhost").unwrap(), tcp)
            .await
        {
            let _ = tls.write_all(b"{}\n").await;
            let mut buf = [0u8; 16];
            let n = timeout(Duration::from_secs(5), tls.read(&mut buf))
                .await
                .unwrap();
            assert!(matches!(n, Ok(0) | Err(_)));
        }

        let text = std::fs::read_to_string(dir.join("allowed.txt")).unwrap();
        assert!(text.trim().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reject_and_not_pair_with_bad_token() {
        let dir = temp_dir("reject_bad_token");
        let (net, mut events) = spawn(server_config(&dir)).unwrap();
        let (secret, server_fp) = parse_uri(&net.pairing_uri());

        let (ccert, ckey) = (dir.join("c.cert"), dir.join("c.key"));
        let client_fp = ensure_identity(&ccert, &ckey, "phone");
        let connector = build_connector(&ccert, &ckey, server_fp).unwrap();

        assert_eq!(
            enroll(&connector, net.enroll_addr(), "ENROLL bad token\n").await,
            "ERR"
        );
        assert!(
            timeout(Duration::from_millis(300), events.recv())
                .await
                .is_err()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reject_with_valid_token() {
        let dir = temp_dir("reject_valid_token");
        let (net, mut events) = spawn(server_config(&dir)).unwrap();
        let (secret, server_fp) = parse_uri(&net.pairing_uri());

        let (ccert, ckey) = (dir.join("c.cert"), dir.join("c.key"));
        let client_fp = ensure_identity(&ccert, &ckey, "phone").unwrap();
        let connector = build_connector(&ccert, &ckey, server_fp).unwrap();

        let enroll_addr = net.enroll_addr();
        let task = {
            let connector = connector.clone();
            let line = format!("ENROLL {secret} Pixel 8\n");
            tokio::spawn(async move { enroll(&connector, enroll_addr, &line).await })
        };

        let PairingEvent::Request(request) = events.recv().await.unwrap();
        request.reject();
        assert_eq!(task.await.unwrap(), "ERR");
        assert!(!net.is_allowed(&client_fp));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn client_refuse_another_server_fingerprints() {
        let dir = temp_dir("pin");
        let (net, _events) = spawn(server_config(&dir)).unwrap();

        let (ccert, ckey) = (dir.join("c.cert"), dir.join("c.key"));
        ensure_identity(&ccert, &ckey, "phone").unwrap();
        let invalid_pin = build_connector(&ccert, &ckey, [7u8; 32]).unwrap();

        let tcp = TcpStream::connect(net.enroll_addr()).await.unwrap();
        let res = invalid_pin
            .connect(ServerName::try_from("localhost").unwrap(), tcp)
            .await;
        assert!(res.is_err());
    }
}
