//! Namf_AIoT (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29518_Namf_AIoT.yaml`.
//!
//! Specification: 3GPP TS 29.518 V20.1.0; 5G System; Access and Mobility Management Services
//!
//! AMF AIoT Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/namf-aiot/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "namf-aiot";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
