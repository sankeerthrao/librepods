//! # librepods-core
//!
//! Cross-platform Rust library implementing the Apple Audio Protocol (AAP/AACP)
//! for communicating with AirPods from non-Apple devices.
//!
//! ## Modules
//! - [`protocol`] — Low-level AACP packet encoding/decoding
//! - [`device`] — Device identification and model database
//! - [`battery`] — Battery status parsing
//! - [`noise_control`] — Noise cancellation mode management
//! - [`ear_detection`] — Ear detection status parsing
//! - [`head_tracking`] — Head orientation and gesture detection
//! - [`settings`] — All 40+ control command identifiers
//! - [`ble`] — BLE proximity pairing message parsing

pub mod protocol;
pub mod device;
pub mod battery;
pub mod noise_control;
pub mod ear_detection;
pub mod head_tracking;
pub mod settings;
pub mod ble;
