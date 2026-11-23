//! Nnssaaf_AIW (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29526_Nnssaaf_AIW.yaml`.
//!
//! Specification: 3GPP TS 29.526, NSSAA Service, version 209.0.0.
//!
//! AAA Interworking Authentication and Authorization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnssaaf-aiw/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnssaaf-aiw";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
