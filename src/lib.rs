use prost::Message;

mod proto {
    include!(concat!(env!("OUT_DIR"), "/cmdproto.rs"));

    pub mod msg {
        include!(concat!(env!("OUT_DIR"), "/cmdproto.msg.rs"));
    }
}

pub use proto::msg::*;
pub use proto::{Cmd, Packet};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("encode error: {0}")]
    Encode(#[from] prost::EncodeError),
    #[error("decode error: {0}")]
    Decode(#[from] prost::DecodeError),
    #[error("unknown cmd: {0}")]
    UnknownCmd(u32),
}

pub type Result<T> = std::result::Result<T, Error>;

/// 将内层消息打包成 Packet bytes，直接送给 WebSocket
pub fn encode<T: Message>(cmd: u32, seq: u32, msg: &T) -> Result<Vec<u8>> {
    let packet = Packet {
        cmd,
        seq,
        payload: msg.encode_to_vec(),
    };
    Ok(packet.encode_to_vec())
}

/// 从 WebSocket 收到的 bytes 解出 Packet
pub fn decode_packet(data: &[u8]) -> Result<Packet> {
    Ok(Packet::decode(data)?)
}

/// 从 Packet.payload 解出具体消息
pub fn decode_payload<T: Message + Default>(payload: &[u8]) -> Result<T> {
    Ok(T::decode(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_1001() {
        let req = M1001Tos {
            username: "alice".into(),
            password: "secret".into(),
        };
        let bytes = encode(Cmd::Cmd1001 as u32, 1, &req).unwrap();

        let packet = decode_packet(&bytes).unwrap();
        assert_eq!(packet.cmd, 1001);
        assert_eq!(packet.seq, 1);

        let decoded: M1001Tos = decode_payload(&packet.payload).unwrap();
        assert_eq!(decoded.username, "alice");
        assert_eq!(decoded.password, "secret");
    }
}
