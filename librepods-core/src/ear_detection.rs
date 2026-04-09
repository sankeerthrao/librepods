//! Ear detection status. Packet: `04 00 04 00 06 00 [primary] [secondary]`

use crate::protocol::AacpPacket;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PodStatus { InEar, OutOfEar, InCase }
impl PodStatus { pub fn from_byte(b: u8) -> Option<Self> { match b { 0=>Some(Self::InEar), 1=>Some(Self::OutOfEar), 2=>Some(Self::InCase), _=>None } } }

#[derive(Debug, Clone, Copy)]
pub struct EarDetectionStatus { pub primary: PodStatus, pub secondary: PodStatus }
impl EarDetectionStatus {
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 2 { return None; }
        Some(Self { primary: PodStatus::from_byte(data[0])?, secondary: PodStatus::from_byte(data[1])? })
    }
    pub fn any_in_ear(&self) -> bool { self.primary == PodStatus::InEar || self.secondary == PodStatus::InEar }
    pub fn both_in_ear(&self) -> bool { self.primary == PodStatus::InEar && self.secondary == PodStatus::InEar }
    pub fn should_play(&self) -> bool { self.any_in_ear() }
}

pub fn set_ear_detection(enabled: bool) -> AacpPacket { AacpPacket::control_command(0x0A, if enabled { 1 } else { 2 }, 0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn both_in() { let s = EarDetectionStatus::parse(&[0, 0]).unwrap(); assert!(s.both_in_ear()); assert!(s.should_play()); }
    #[test] fn one_out() { let s = EarDetectionStatus::parse(&[0, 1]).unwrap(); assert!(!s.both_in_ear()); assert!(s.any_in_ear()); }
    #[test] fn both_case() { let s = EarDetectionStatus::parse(&[2, 2]).unwrap(); assert!(!s.should_play()); }
    #[test] fn toggle() { assert_eq!(set_ear_detection(true).encode()[7], 1); }
}
