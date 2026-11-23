//! SS_DAProfileManagement (API version 1.1.1-alpha.1)
//!
//! Generated from `TS29549_SS_DAProfileManagement.yaml`.
//!
//! Specification: 3GPP TS 29.549 V20.0.0 Service Enabler Architecture Layer for Verticals (SEAL); Application Programming Interface (API) specification; Stage 3.
//!
//! SS_DAProfileManagement service to manage digital asset profile on a DA server.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ss-da-pm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
