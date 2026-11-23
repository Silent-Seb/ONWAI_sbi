//! 3gpp-akma (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29522_AKMA.yaml`.
//!
//! Specification: 3GPP TS 29.522 V20.0.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for AKMA.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-akma/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "akma")]
pub mod client;
#[cfg(feature = "akma")]
pub mod ops;
#[cfg(all(feature = "akma", feature = "server"))]
pub mod server;
