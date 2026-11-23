//! AIOTF Ambient IoT Service (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29569_Naiotf_AIoT.yaml`.
//!
//! Specification: 3GPP TS 29.569 V20.1.0; Ambient IoT Function (AIOTF) Services.
//!
//! API for the Naiotf_AIoT Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naiotf-aiot/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "naiotf-aiot";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
