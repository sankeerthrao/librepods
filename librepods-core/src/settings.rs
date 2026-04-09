//! All 40+ control command identifiers from iOS 19.1 BT stack.

use crate::protocol::AacpPacket;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ControlCommand {
    MicMode=0x01, ButtonSendMode=0x05, OwnsConnection=0x06, EarDetection=0x0A,
    ListeningMode=0x0D, VoiceTrigger=0x12, SingleClickMode=0x14, DoubleClickMode=0x15,
    ClickHoldMode=0x16, DoubleClickInterval=0x17, ClickHoldInterval=0x18,
    ListeningModeConfigs=0x1A, OneBudAncMode=0x1B, CrownRotationDirection=0x1C,
    AutoAnswerMode=0x1E, ChimeVolume=0x1F, ConnectAutomatically=0x20,
    VolumeSwipeInterval=0x23, CallManagement=0x24, VolumeSwipeMode=0x25,
    AdaptiveVolume=0x26, SoftwareMute=0x27, ConversationDetect=0x28, Ssl=0x29,
    HearingAidConfig=0x2C, AutoAncStrength=0x2E, HpsGainSwipe=0x2F, HrmState=0x30,
    InCaseTone=0x31, SiriMultitone=0x32, HearingAssist=0x33,
    AllowOffListeningMode=0x34, SleepDetection=0x35, AllowAutoConnect=0x36,
    PpeToggle=0x37, PpeCapLevel=0x38, RawGestures=0x39, TemporaryPairing=0x3A,
    DynamicEndOfCharge=0x3B, SystemSiriMessage=0x3C, HearingAidGeneric=0x3D,
    UplinkEqBud=0x3E, UplinkEqSource=0x3F, InCaseToneVolume=0x40, DisableButtonInput=0x41,
}

impl ControlCommand {
    pub fn packet(self, v: u8) -> AacpPacket { AacpPacket::control_command(self as u8, v, 0) }
    pub fn dual_packet(self, r: u8, l: u8) -> AacpPacket { AacpPacket::control_command(self as u8, r, l) }
}

pub fn toggle(cmd: ControlCommand, on: bool) -> AacpPacket { cmd.packet(if on { 1 } else { 2 }) }

/// Case charging sound toggle (non-AACP packet: `12 3A 00 01 00 08 [setting]`)
pub fn case_charging_sound(enabled: bool) -> Vec<u8> { vec![0x12, 0x3A, 0x00, 0x01, 0x00, 0x08, if enabled { 0x00 } else { 0x01 }] }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicMode { Automatic, Right, Left }
impl MicMode { pub fn to_byte(self) -> u8 { match self { Self::Automatic=>0, Self::Right=>1, Self::Left=>2 } } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickHoldAction { NoiseControl, Siri }
impl ClickHoldAction { pub fn to_byte(self) -> u8 { match self { Self::NoiseControl=>1, Self::Siri=>5 } } }

pub fn set_click_hold(right: ClickHoldAction, left: ClickHoldAction) -> AacpPacket {
    ControlCommand::ClickHoldMode.dual_packet(right.to_byte(), left.to_byte())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h2b(h: &str) -> Vec<u8> { h.split_whitespace().map(|s| u8::from_str_radix(s, 16).unwrap()).collect() }
    #[test] fn mic_auto() { assert_eq!(ControlCommand::MicMode.packet(0).encode(), h2b("04 00 04 00 09 00 01 00 00 00 00")); }
    #[test] fn click_hold() { let p = set_click_hold(ClickHoldAction::NoiseControl, ClickHoldAction::Siri); assert_eq!(p.encode()[7], 1); assert_eq!(p.encode()[8], 5); }
    #[test] fn case_sound() { assert_eq!(case_charging_sound(true), h2b("12 3A 00 01 00 08 00")); assert_eq!(case_charging_sound(false), h2b("12 3A 00 01 00 08 01")); }
    #[test] fn toggle_cmd() { assert_eq!(toggle(ControlCommand::EarDetection, true).encode()[7], 1); }
}
