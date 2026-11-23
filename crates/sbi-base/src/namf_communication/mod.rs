//! Namf_Communication (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29518_Namf_Communication.yaml`.
//!
//! Specification: 3GPP TS 29.518 V20.1.0; 5G System; Access and Mobility Management Services
//!
//! AMF Communication Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/namf-comm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "namf-comm";

#[cfg(feature = "namf-communication")]
pub mod client;
#[cfg(feature = "namf-communication")]
pub mod ops;
#[cfg(all(feature = "namf-communication", feature = "server"))]
pub mod server;
