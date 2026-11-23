//! GBA BSF Nbsp_GBA Service (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29309_Nbsp_GBA.yaml`.
//!
//! Specification: 3GPP TS 29.309 V20.0.0; 5G System; Bootstrapping Server Function (GBA BSF) Services; Stage 3
//!
//! GBA BSF Nbsp_GBA Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nbsp-gba/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nbsp-gba";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
