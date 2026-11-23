//! SMAS Registration Service (API version 1.0.0)
//!
//! Generated from `TS29437_SS_SmSmasRegistration.yaml`.
//!
//! Specification: 3GPP TS 29.437 V19.0.0; Service Enabler Architecture Layer for Verticals (SEAL); Metaverse Enablement Services; Stage 3.
//!
//! SM Server SMAS Registration Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ssm-smasr/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
