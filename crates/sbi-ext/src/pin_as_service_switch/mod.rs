//! PIN Server Service Switch Information Service (API version 1.1.0)
//!
//! Generated from `TS29583_PIN_ASServiceSwitch.yaml`.
//!
//! Specification: 3GPP TS 29.583 V19.1.0; Application layer support for Personal IoT Network (PINAPP); Personal IoT Network (PIN) Server Services; Stage 3.
//!
//! PIN Server Service Switch Information Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/pin-as-serviceswitch/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
