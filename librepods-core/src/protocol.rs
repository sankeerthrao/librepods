//! AAP/AACP protocol packet encoding and decoding.
//!
//! The Apple Audio Protocol runs on L2CAP with PSM 0x1001.
//! AACP packets: `04 00 04 00 [opcode LE16] [data...]`

use thiserror::Error;

pub const AIRPODS_PSM: u16 = 0x1001;
pub const AACP_HEADER: [u8; 4] = [0x04, 0x00, 0x04, 0x00];

pub const HANDSHAKE: [u8; 16] = [
    0x00, 0x00, 0x04, 0x00, 0x01, 0x00, 0x02, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

pub const FEATURE_ENABLE: [u8; 14] = [
    0x04, 0x00, 0x04, 0x00, 0x4D, 0x00, 0xFF, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

pub const NOTIFICATION_REQUEST: [u8; 10] = [
    0x04, 0x00, 0x04, 0x00, 0x0F, 0x00, 0xFF, 0xFF, 0xFE, 0xFF,
];

pub const HEAD_TRACKING_START: [u8; 28] = [
    0x04, 0x00, 0x04, 0x00, 0x17, 0x00, 0x00, 0x00,
    0x10, 0x00, 0x10, 0x00, 0x08, 0xA1, 0x02, 0x42,
    0x0B, 0x08, 0x0E, 0x10, 0x02, 0x1A, 0x05, 0x01,
    0x40, 0x9C, 0x00, 0x00,
];

pub const HEAD_TRACKING_STOP: [u8; 29] = [
    0x04, 0x00, 0x04, 0x00, 0x17, 0x00, 0x00, 0x00,
    0x10, 0x00, 0x11, 0x00, 0x08, 0x7E, 0x10, 0x02,
    0x42, 0x0B, 0x08, 0x4E, 0x10, 0x02, 0x1A, 0x05,
    0x01, 0x00, 0x00, 0x00, 0x00,
];

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("Packet too short: expected >= {expected}, got {actual}")]
    PacketTooShort { expected: usize, actual: usize },
    #[error("Invalid header: {0:02X?}")]
    InvalidHeader([u8; 4]),
    #[error("Unknown opcode: 0x{0:04X}")]
    UnknownOpcode(u16),
    #[error("Invalid data: {0}")]
    InvalidData(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum AacpOpcode {
    Battery = 0x0004,
    EarDetection = 0x0006,
    Control = 0x0009,
    NotificationRequest = 0x000F,
    HeadTracking = 0x0017,
    Rename = 0x001A,
    Metadata = 0x001D,
    ConversationalAwareness = 0x004B,
    FeatureEnable = 0x004D,
    Accessibility = 0x0053,
}

impl AacpOpcode {
    pub fn from_le_bytes(bytes: [u8; 2]) -> Result<Self, ProtocolError> {
        let val = u16::from_le_bytes(bytes);
        match val {
            0x0004 => Ok(Self::Battery),
            0x0006 => Ok(Self::EarDetection),
            0x0009 => Ok(Self::Control),
            0x000F => Ok(Self::NotificationRequest),
            0x0017 => Ok(Self::HeadTracking),
            0x001A => Ok(Self::Rename),
            0x001D => Ok(Self::Metadata),
            0x004B => Ok(Self::ConversationalAwareness),
            0x004D => Ok(Self::FeatureEnable),
            0x0053 => Ok(Self::Accessibility),
            other => Err(ProtocolError::UnknownOpcode(other)),
        }
    }
    pub fn to_le_bytes(self) -> [u8; 2] { (self as u16).to_le_bytes() }
}

#[derive(Debug, Clone)]
pub struct AacpPacket {
    pub opcode: AacpOpcode,
    pub data: Vec<u8>,
}

impl AacpPacket {
    pub fn parse(raw: &[u8]) -> Result<Self, ProtocolError> {
        if raw.len() < 6 {
            return Err(ProtocolError::PacketTooShort { expected: 6, actual: raw.len() });
        }
        let header: [u8; 4] = raw[0..4].try_into().unwrap();
        if header != AACP_HEADER {
            return Err(ProtocolError::InvalidHeader(header));
        }
        let opcode = AacpOpcode::from_le_bytes([raw[4], raw[5]])?;
        Ok(AacpPacket { opcode, data: raw[6..].to_vec() })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(6 + self.data.len());
        buf.extend_from_slice(&AACP_HEADER);
        buf.extend_from_slice(&self.opcode.to_le_bytes());
        buf.extend_from_slice(&self.data);
        buf
    }

    pub fn control_command(id: u8, d1: u8, d2: u8) -> Self {
        AacpPacket { opcode: AacpOpcode::Control, data: vec![id, d1, d2, 0x00, 0x00] }
    }

    pub fn rename(name: &str) -> Self {
        let nb = name.as_bytes();
        let mut data = vec![0x01, nb.len() as u8, 0x00];
        data.extend_from_slice(nb);
        AacpPacket { opcode: AacpOpcode::Rename, data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h2b(h: &str) -> Vec<u8> { h.split_whitespace().map(|s| u8::from_str_radix(s, 16).unwrap()).collect() }

    #[test]
    fn parse_battery_packet() {
        let pkt = AacpPacket::parse(&h2b("04 00 04 00 04 00 03 02 01 64 02 01")).unwrap();
        assert_eq!(pkt.opcode, AacpOpcode::Battery);
    }
    #[test]
    fn parse_noise_control() {
        let pkt = AacpPacket::parse(&h2b("04 00 04 00 09 00 0D 02 00 00 00")).unwrap();
        assert_eq!(pkt.opcode, AacpOpcode::Control);
        assert_eq!(pkt.data[0], 0x0D);
        assert_eq!(pkt.data[1], 0x02);
    }
    #[test]
    fn encode_roundtrip() {
        let orig = h2b("04 00 04 00 09 00 0D 04 00 00 00");
        let pkt = AacpPacket::parse(&orig).unwrap();
        assert_eq!(pkt.encode(), orig);
    }
    #[test]
    fn control_command_builder() {
        let pkt = AacpPacket::control_command(0x0D, 0x02, 0x00);
        assert_eq!(pkt.encode(), h2b("04 00 04 00 09 00 0D 02 00 00 00"));
    }
    #[test]
    fn rename_builder() {
        let pkt = AacpPacket::rename("MyPods");
        let e = pkt.encode();
        assert_eq!(&e[9..15], b"MyPods");
    }
    #[test]
    fn invalid_header() { assert!(AacpPacket::parse(&h2b("FF FF FF FF 09 00 00")).is_err()); }
    #[test]
    fn too_short() { assert!(AacpPacket::parse(&[0x04, 0x00]).is_err()); }
}
