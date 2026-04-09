//! Battery status parsing. Format: `04 00 04 00 04 00 [count] ([comp] 01 [level] [status] 01)*`

use crate::protocol::ProtocolError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BatteryComponent { Right, Left, Case, Unknown(u8) }
impl BatteryComponent { pub fn from_byte(b: u8) -> Self { match b { 0x02=>Self::Right, 0x04=>Self::Left, 0x08=>Self::Case, o=>Self::Unknown(o) } } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargingState { Unknown, Charging, Discharging, Disconnected }
impl ChargingState { pub fn from_byte(b: u8) -> Self { match b { 0x01=>Self::Charging, 0x02=>Self::Discharging, 0x04=>Self::Disconnected, _=>Self::Unknown } } }

#[derive(Debug, Clone, Copy)]
pub struct BatteryStatus { pub component: BatteryComponent, pub level: u8, pub state: ChargingState }

#[derive(Debug, Clone)]
pub struct BatteryReport { pub components: Vec<BatteryStatus> }

impl BatteryReport {
    pub fn parse(data: &[u8]) -> Result<Self, ProtocolError> {
        if data.is_empty() { return Err(ProtocolError::InvalidData("Empty battery data".into())); }
        let count = data[0] as usize;
        let mut comps = Vec::with_capacity(count);
        let mut off = 1;
        for _ in 0..count {
            if off + 4 >= data.len() { break; }
            comps.push(BatteryStatus { component: BatteryComponent::from_byte(data[off]), level: data[off+2], state: ChargingState::from_byte(data[off+3]) });
            off += 5;
        }
        Ok(BatteryReport { components: comps })
    }
    pub fn left(&self) -> Option<&BatteryStatus> { self.components.iter().find(|c| c.component == BatteryComponent::Left) }
    pub fn right(&self) -> Option<&BatteryStatus> { self.components.iter().find(|c| c.component == BatteryComponent::Right) }
    pub fn case_battery(&self) -> Option<&BatteryStatus> { self.components.iter().find(|c| c.component == BatteryComponent::Case) }
    pub fn min_level(&self) -> Option<u8> { self.components.iter().filter(|c| c.state != ChargingState::Disconnected).map(|c| c.level).min() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h2b(h: &str) -> Vec<u8> { h.split_whitespace().map(|s| u8::from_str_radix(s, 16).unwrap()).collect() }
    #[test]
    fn parse_full_report() {
        let data = h2b("03 02 01 64 02 01 04 01 63 01 01 08 01 11 02 01");
        let r = BatteryReport::parse(&data).unwrap();
        assert_eq!(r.components.len(), 3);
        assert_eq!(r.left().unwrap().level, 99);
        assert_eq!(r.right().unwrap().level, 100);
        assert_eq!(r.case_battery().unwrap().level, 17);
        assert_eq!(r.min_level(), Some(17));
    }
    #[test] fn empty_data() { assert!(BatteryReport::parse(&[]).is_err()); }
}
