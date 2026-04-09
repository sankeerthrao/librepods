//! Head tracking: sensor data parsing, orientation calculation, gesture detection.
//! Offsets: orientation1=43, orientation2=45, orientation3=47, h_accel=51, v_accel=53

#[derive(Debug, Clone, Copy, Default)]
pub struct HeadOrientation { pub pitch: f64, pub yaw: f64 }

#[derive(Debug, Clone, Copy)]
pub struct SensorData { pub o1: i16, pub o2: i16, pub o3: i16, pub h_accel: i16, pub v_accel: i16, pub seq: u16 }

impl SensorData {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        if raw.len() < 55 { return None; }
        Some(Self {
            seq: u16::from_le_bytes([raw[12], raw[13]]),
            o1: i16::from_le_bytes([raw[43], raw[44]]),
            o2: i16::from_le_bytes([raw[45], raw[46]]),
            o3: i16::from_le_bytes([raw[47], raw[48]]),
            h_accel: i16::from_le_bytes([raw[51], raw[52]]),
            v_accel: i16::from_le_bytes([raw[53], raw[54]]),
        })
    }
}

pub fn is_tracking_packet(raw: &[u8]) -> bool {
    if raw.len() < 55 { return false; }
    let h = &raw[..12];
    h == [0x04,0x00,0x04,0x00,0x17,0x00,0x00,0x00,0x10,0x00,0x45,0x00] ||
    h == [0x04,0x00,0x04,0x00,0x17,0x00,0x00,0x00,0x10,0x00,0x44,0x00]
}

pub struct HeadTracker { o1_n: f64, o2_n: f64, o3_n: f64, samples: Vec<[i16;3]>, pub calibrated: bool }
impl HeadTracker {
    pub fn new() -> Self { Self { o1_n: 19000.0, o2_n: 0.0, o3_n: 0.0, samples: Vec::new(), calibrated: false } }
    pub fn add_sample(&mut self, d: &SensorData) -> bool {
        if self.calibrated { return true; }
        self.samples.push([d.o1, d.o2, d.o3]);
        if self.samples.len() >= 10 { self.calibrate(); true } else { false }
    }
    fn calibrate(&mut self) {
        let n = self.samples.len() as f64;
        self.o1_n = self.samples.iter().map(|s| s[0] as f64).sum::<f64>() / n;
        self.o2_n = self.samples.iter().map(|s| s[1] as f64).sum::<f64>() / n;
        self.o3_n = self.samples.iter().map(|s| s[2] as f64).sum::<f64>() / n;
        self.calibrated = true;
    }
    pub fn orientation(&self, d: &SensorData) -> HeadOrientation {
        if !self.calibrated { return HeadOrientation::default(); }
        let o2 = d.o2 as f64 - self.o2_n;
        let o3 = d.o3 as f64 - self.o3_n;
        HeadOrientation { pitch: (o2 + o3) / 2.0 / 32000.0 * 180.0, yaw: (o2 - o3) / 2.0 / 32000.0 * 180.0 }
    }
}
impl Default for HeadTracker { fn default() -> Self { Self::new() } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture { Nod, Shake }
impl std::fmt::Display for Gesture { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match self { Self::Nod => write!(f, "Yes"), Self::Shake => write!(f, "No") } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sensor_parse() {
        let mut raw = vec![0u8; 55];
        raw[43] = 0x10; raw[44] = 0x27;
        let d = SensorData::parse(&raw).unwrap();
        assert_eq!(d.o1, 10000);
    }
    #[test] fn tracking_detect() {
        let mut p = vec![0x04,0x00,0x04,0x00,0x17,0x00,0x00,0x00,0x10,0x00,0x45,0x00];
        p.extend(vec![0u8; 43]);
        assert!(is_tracking_packet(&p));
    }
    #[test] fn calibration() {
        let mut t = HeadTracker::new();
        for i in 0..10 { t.add_sample(&SensorData { o1: 19000, o2: 100, o3: -50, h_accel: 0, v_accel: 0, seq: i }); }
        assert!(t.calibrated);
    }
}
