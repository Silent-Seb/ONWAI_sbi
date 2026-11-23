//! SS_NetworkResourceAdaptation (API version 1.4.0-alpha.2)
//!
//! Generated from `TS29549_SS_NetworkResourceAdaptation.yaml`.
//!
//! Specification: 3GPP TS 29.549 V20.1.0; Service Enabler Architecture Layer for Verticals (SEAL); Application Programming Interface (API) specification; Stage 3.
//!
//! SS Network Resource Adaptation Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ss-nra/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
