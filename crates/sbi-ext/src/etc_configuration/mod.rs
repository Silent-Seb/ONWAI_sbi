//! ETC_Configuration (API version 1.1.1)
//!
//! Generated from `TS24549_ETC_Configuration.yaml`.
//!
//! Specification: 3GPP TS 24.549 V19.2.0 Application Data Analytics Enablement Service; Stage 3.
//!
//! API for event triggered network slice adaptation configuration.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/su_nsc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
