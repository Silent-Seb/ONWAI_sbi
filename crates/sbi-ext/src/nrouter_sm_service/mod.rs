//! Nrouter_SMService Service API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29577_Nrouter_SMService.yaml`.
//!
//! Specification: 3GPP TS 29.577 V20.0.0; 5G System; IP Short Message Gateway and SMS Router For Short Message Services; Stage 3
//!
//! SMS Router SMService.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nrouter-smservice/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nrouter-smservice";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
