//! Naf_ProSe API (API version 1.2.1)
//!
//! Generated from `TS29557_Naf_ProSe.yaml`.
//!
//! Specification: 3GPP TS 29.557 V19.4.0; 5G System; Application Function ProSe Service; Stage 3.
//!
//! Naf_ProSe Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naf-prose/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "naf-prose";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
