use tokio_util::{
    bytes::BytesMut,
    codec::{Decoder, Encoder},
};

use super::packet::Packet;

const MAX_LINE_LEN: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid json format: {0}")]
    Json(#[from] serde_json::error::Error),

    #[error("content too long (more than {MAX_LINE_LEN} byte)")]
    ContentTooLong,
}

#[derive(Debug, Default)]
pub struct PacketCodec {
    scanned: usize,
}

impl Decoder for PacketCodec {
    type Item = Packet;
    type Error = CodecError;

    fn decode(&mut self, source: &mut BytesMut) -> Result<Option<Packet>, CodecError> {
        loop {
            let Some(offset) = source[self.scanned..].iter().position(|b| *b == b'\n') else {
                if source.len() > MAX_LINE_LEN {
                    return Err(CodecError::ContentTooLong);
                };

                self.scanned = source.len();

                return Ok(None);
            };

            let newline_idx = self.scanned + offset;
            self.scanned = 0;
            let mut line = source.split_to(newline_idx + 1);
            line.truncate(newline_idx);

            if line.len() > MAX_LINE_LEN {
                return Err(CodecError::ContentTooLong);
            }

            if line.is_empty() {
                continue;
            }

            return Ok(Some(serde_json::from_slice(&line)?));
        }
    }
}

impl Encoder<Packet> for PacketCodec {
    type Error = CodecError;

    fn encode(&mut self, item: Packet, dst: &mut BytesMut) -> Result<(), Self::Error> {
        let json = serde_json::to_vec(&item)?;
        dst.reserve(json.len() + 1);
        dst.extend_from_slice(&json);
        dst.extend_from_slice(b"\n");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{messages::Notification, packet::Body};

    #[test]
    fn should_encode_and_decode() {
        let mut codec = PacketCodec::default();
        let mut buf = BytesMut::new();
        let source = Packet::new(
            1,
            Body::Notification(Notification {
                icon: "icon base64".into(),
                app: "Whatsapp".into(),
                title: "Prabowo S".into(),
                text: "Hai Antek Antek asing".into(),
            }),
        );

        codec.encode(source, &mut buf).unwrap();
        let result = codec.decode(&mut buf).unwrap().unwrap();
        assert_eq!(result.id, 1);
    }

    #[test]
    fn wait_for_chunked_msg() {
        let mut codec = PacketCodec::default();
        let mut buf = BytesMut::from(&br#"{"id":2,"type":"slider","body":{"#[..]);
        assert!(codec.decode(&mut buf).unwrap().is_none());

        buf.extend_from_slice(b"\"key\":\"left\"}}\n");
        assert!(codec.decode(&mut buf).unwrap().is_some());
    }
}
