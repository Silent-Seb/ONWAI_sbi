//! Nmnpf_NPStatus (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29578_Nmnpf_NPStatus.yaml`.
//!
//! Specification: 3GPP TS 29.578 V20.0.0; Mobile Number Portability Services.
//!
//! Nmnpf Number Portability Status Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmnpf-npstatus/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmnpf-npstatus";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
