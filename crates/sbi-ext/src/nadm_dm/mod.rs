//! Nadm_DM (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29369_Nadm_DM.yaml`.
//!
//! Specification: 3GPP TS 29.369 Ambient IoT Data Management Services, version 20.1.0
//!
//! Nadm Data Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nadm-dm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nadm-dm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
