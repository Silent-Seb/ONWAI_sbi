//! 5G-EIR Equipment Identity Check (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29511_N5g-eir_EquipmentIdentityCheck.yaml`.
//!
//! Specification: 3GPP TS 29.511 V20.0.0; 5G System; Equipment Identity Register Services; Stage 3
//!
//! 5G-EIR Equipment Identity Check Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/n5g-eir-eic/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "n5g-eir-eic";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
