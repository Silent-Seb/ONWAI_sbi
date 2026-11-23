//! NRF OAuth2 (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29510_Nnrf_AccessToken.yaml`.
//!
//! Specification: 3GPP TS 29.510 V20.0.0; 5G System; Network Function Repository Services; Stage 3
//!
//! NRF OAuth2 Authorization.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "nnrf-access-token")]
pub mod client;
#[cfg(feature = "nnrf-access-token")]
pub mod ops;
#[cfg(all(feature = "nnrf-access-token", feature = "server"))]
pub mod server;
