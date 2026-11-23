//! Nadm_Sec (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29369_Nadm_Sec.yaml`.
//!
//! Specification: 3GPP TS 29.369 Ambient IoT Data Management Services, version 20.0.0
//!
//! Nadm_Sec Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nadm-sec/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nadm-sec";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
