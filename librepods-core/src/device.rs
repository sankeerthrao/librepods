//! AirPods device model database and identification.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AirPodsModel {
    AirPods1, AirPods2, AirPods3, AirPods4, AirPods4Anc,
    AirPodsMax, AirPodsMaxUsbC, AirPodsPro, AirPodsPro2, AirPodsPro2UsbC,
    Unknown(u16),
}

impl AirPodsModel {
    pub fn from_ble_model(hi: u8, lo: u8) -> Self {
        match ((hi as u16) << 8) | lo as u16 {
            0x0220 => Self::AirPods1, 0x0F20 => Self::AirPods2,
            0x1320 => Self::AirPods3, 0x1920 => Self::AirPods4,
            0x1B20 => Self::AirPods4Anc, 0x0A20 => Self::AirPodsMax,
            0x1F20 => Self::AirPodsMaxUsbC, 0x0E20 => Self::AirPodsPro,
            0x1420 => Self::AirPodsPro2, 0x2420 => Self::AirPodsPro2UsbC,
            v => Self::Unknown(v),
        }
    }
    pub fn supports_anc(&self) -> bool {
        matches!(self, Self::AirPodsPro | Self::AirPodsPro2 | Self::AirPodsPro2UsbC | Self::AirPods4Anc | Self::AirPodsMax | Self::AirPodsMaxUsbC)
    }
    pub fn supports_adaptive(&self) -> bool {
        matches!(self, Self::AirPodsPro2 | Self::AirPodsPro2UsbC | Self::AirPods4Anc)
    }
    pub fn supports_head_tracking(&self) -> bool {
        matches!(self, Self::AirPodsPro | Self::AirPodsPro2 | Self::AirPodsPro2UsbC | Self::AirPods3 | Self::AirPods4 | Self::AirPods4Anc | Self::AirPodsMax | Self::AirPodsMaxUsbC)
    }
    pub fn supports_hearing_aid(&self) -> bool {
        matches!(self, Self::AirPodsPro2 | Self::AirPodsPro2UsbC)
    }
    pub fn name(&self) -> &str {
        match self {
            Self::AirPods1 => "AirPods (1st Gen)", Self::AirPods2 => "AirPods (2nd Gen)",
            Self::AirPods3 => "AirPods (3rd Gen)", Self::AirPods4 => "AirPods (4th Gen)",
            Self::AirPods4Anc => "AirPods 4 (ANC)", Self::AirPodsMax => "AirPods Max",
            Self::AirPodsMaxUsbC => "AirPods Max (USB-C)", Self::AirPodsPro => "AirPods Pro",
            Self::AirPodsPro2 => "AirPods Pro 2", Self::AirPodsPro2UsbC => "AirPods Pro 2 (USB-C)",
            Self::Unknown(_) => "Unknown AirPods",
        }
    }
}
impl fmt::Display for AirPodsModel { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.name()) } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceColor { White, Black, Red, Blue, Pink, Gray, Silver, Gold, RoseGold, SpaceGray, DarkBlue, LightBlue, Yellow, Unknown(u8) }
impl DeviceColor {
    pub fn from_byte(b: u8) -> Self {
        match b { 0=>Self::White, 1=>Self::Black, 2=>Self::Red, 3=>Self::Blue, 4=>Self::Pink, 5=>Self::Gray, 6=>Self::Silver, 7=>Self::Gold, 8=>Self::RoseGold, 9=>Self::SpaceGray, 0xA=>Self::DarkBlue, 0xB=>Self::LightBlue, 0xC=>Self::Yellow, o=>Self::Unknown(o) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState { Disconnected, Idle, Music, Call, Ringing, HangingUp, Unknown(u8) }
impl ConnectionState {
    pub fn from_byte(b: u8) -> Self {
        match b { 0x00=>Self::Disconnected, 0x04=>Self::Idle, 0x05=>Self::Music, 0x06=>Self::Call, 0x07=>Self::Ringing, 0x09=>Self::HangingUp, o=>Self::Unknown(o) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn model_from_ble() { assert_eq!(AirPodsModel::from_ble_model(0x14, 0x20), AirPodsModel::AirPodsPro2); }
    #[test] fn capabilities() { assert!(AirPodsModel::AirPodsPro2.supports_anc()); assert!(AirPodsModel::AirPodsPro2.supports_adaptive()); assert!(!AirPodsModel::AirPods1.supports_anc()); }
    #[test] fn color_parse() { assert_eq!(DeviceColor::from_byte(0x09), DeviceColor::SpaceGray); }
    #[test] fn conn_state() { assert_eq!(ConnectionState::from_byte(0x05), ConnectionState::Music); }
}
