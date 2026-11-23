//! Nsmf_NIDD (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29542_Nsmf_NIDD.yaml`.
//!
//! Specification: 3GPP TS 29.542 V20.0.0; 5G System; Session Management Services for Non-IP Data Delivery (NIDD); Stage 3
//!
//! SMF NIDD Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsmf-nidd/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nsmf-nidd";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
