//! Noise control mode management. Command 0x0D: `04 00 04 00 09 00 0D [mode] 00 00 00`

use crate::protocol::AacpPacket;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoiseControlMode { Off, NoiseCancellation, Transparency, Adaptive }

impl NoiseControlMode {
    pub fn from_byte(b: u8) -> Option<Self> {
        match b { 0x01=>Some(Self::Off), 0x02=>Some(Self::NoiseCancellation), 0x03=>Some(Self::Transparency), 0x04=>Some(Self::Adaptive), _=>None }
    }
    pub fn to_byte(self) -> u8 { match self { Self::Off=>1, Self::NoiseCancellation=>2, Self::Transparency=>3, Self::Adaptive=>4 } }
    pub fn to_packet(self) -> AacpPacket { AacpPacket::control_command(0x0D, self.to_byte(), 0) }
    pub fn name(&self) -> &str { match self { Self::Off=>"Off", Self::NoiseCancellation=>"ANC", Self::Transparency=>"Transparency", Self::Adaptive=>"Adaptive" } }
}

/// Listening mode config bitmask (command 0x1A). Off=0x01, ANC=0x02, Transparency=0x04, Adaptive=0x08
pub fn listening_mode_config_packet(mask: u8) -> AacpPacket { AacpPacket::control_command(0x1A, mask, 0) }

/// Adaptive ANC strength (command 0x2E), 0–100
pub fn adaptive_strength_packet(level: u8) -> AacpPacket { AacpPacket::control_command(0x2E, level.min(100), 0) }

/// Toggle conversational awareness (command 0x28)
pub fn conversational_awareness_packet(enabled: bool) -> AacpPacket { AacpPacket::control_command(0x28, if enabled { 1 } else { 2 }, 0) }

#[cfg(test)]
mod tests {
    use super::*;
    fn h2b(h: &str) -> Vec<u8> { h.split_whitespace().map(|s| u8::from_str_radix(s, 16).unwrap()).collect() }
    #[test] fn roundtrip() { for m in [NoiseControlMode::Off, NoiseControlMode::NoiseCancellation, NoiseControlMode::Transparency, NoiseControlMode::Adaptive] { assert_eq!(NoiseControlMode::from_byte(m.to_byte()), Some(m)); } }
    #[test] fn packet() { assert_eq!(NoiseControlMode::NoiseCancellation.to_packet().encode(), h2b("04 00 04 00 09 00 0D 02 00 00 00")); }
    #[test] fn adaptive_strength() { let p = adaptive_strength_packet(75); assert_eq!(p.encode()[7], 75); }
    #[test] fn adaptive_clamp() { assert_eq!(adaptive_strength_packet(200).encode()[7], 100); }
    #[test] fn ca_toggle() { assert_eq!(conversational_awareness_packet(true).encode()[7], 1); assert_eq!(conversational_awareness_packet(false).encode()[7], 2); }
}
