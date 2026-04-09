//! BLE Proximity Pairing Message parser (Apple company ID 0x004C, prefix 0x07).

use crate::device::{AirPodsModel, DeviceColor, ConnectionState};
use crate::protocol::ProtocolError;

fn nibble_to_pct(n: u8) -> Option<u8> { if n <= 9 { Some(n*10) } else if n <= 0x0E { Some(100) } else { None } }

#[derive(Debug, Clone)]
pub struct ProximityPairingMessage {
    pub paired: bool, pub model: AirPodsModel,
    pub left_battery: Option<u8>, pub right_battery: Option<u8>, pub case_battery: Option<u8>,
    pub left_in_ear: bool, pub right_in_ear: bool, pub both_in_case: bool, pub primary_left: bool,
    pub left_charging: bool, pub right_charging: bool, pub case_charging: bool,
    pub lid_open: bool, pub color: DeviceColor, pub connection_state: ConnectionState,
}

impl ProximityPairingMessage {
    pub fn parse(data: &[u8]) -> Result<Self, ProtocolError> {
        if data.len() < 11 || data[0] != 0x07 {
            return Err(ProtocolError::InvalidData("Not a proximity pairing message".into()));
        }
        let paired = data[2] == 0x01;
        let model = AirPodsModel::from_ble_model(data[3], data[4]);
        let status = data[5];
        let primary_left = (status & 0x20) != 0;
        let in_case = (status & 0x40) != 0;
        let flipped = !primary_left;
        let xor = flipped ^ in_case;
        let left_in_ear = if xor { (status & 0x08) != 0 } else { (status & 0x02) != 0 };
        let right_in_ear = if xor { (status & 0x02) != 0 } else { (status & 0x08) != 0 };
        let both_in_case = (status & 0x04) != 0;
        let bb = data[6]; let hi = (bb >> 4) & 0xF; let lo = bb & 0xF;
        let (lb, rb) = if primary_left { (nibble_to_pct(hi), nibble_to_pct(lo)) } else { (nibble_to_pct(lo), nibble_to_pct(hi)) };
        let fc = data[7]; let cb = nibble_to_pct((fc >> 4) & 0xF);
        let flags = fc & 0xF;
        let rc_raw = (flags & 1) != 0; let lc_raw = (flags & 2) != 0; let cc = (flags & 4) != 0;
        let (lc, rc) = if xor { (lc_raw, rc_raw) } else { (rc_raw, lc_raw) };
        let lid = data[8]; let lid_open = (lid & 0x08) == 0;
        Ok(Self { paired, model, left_battery: lb, right_battery: rb, case_battery: cb,
            left_in_ear, right_in_ear, both_in_case, primary_left,
            left_charging: lc, right_charging: rc, case_charging: cc,
            lid_open, color: DeviceColor::from_byte(data[9]), connection_state: ConnectionState::from_byte(data[10]) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h2b(h: &str) -> Vec<u8> { h.split_whitespace().map(|s| u8::from_str_radix(s, 16).unwrap()).collect() }
    #[test] fn parse_pro() {
        let m = ProximityPairingMessage::parse(&h2b("07 12 01 0E 20 62 A7 B3 09 02 04")).unwrap();
        assert!(m.paired); assert_eq!(m.model, AirPodsModel::AirPodsPro);
        assert_eq!(m.color, DeviceColor::Red); assert_eq!(m.connection_state, ConnectionState::Idle);
    }
    #[test] fn not_prox() { assert!(ProximityPairingMessage::parse(&h2b("08 12 01 0E 20 62 A7 B3 09 02 04")).is_err()); }
    #[test] fn nibble() { assert_eq!(super::nibble_to_pct(5), Some(50)); assert_eq!(super::nibble_to_pct(0xA), Some(100)); assert_eq!(super::nibble_to_pct(0xF), None); }
}
