//! Ntsctsf_ASTI Service API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29565_Ntsctsf_ASTI.yaml`.
//!
//! Specification: 3GPP TS 29.565 V20.0.0; 5G System; Time Sensitive Communication and Time Synchronization Function Services; Stage 3.
//!
//! TSCTSF Access Stratum time distribution configuration Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ntsctsf-asti/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ntsctsf-asti";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
