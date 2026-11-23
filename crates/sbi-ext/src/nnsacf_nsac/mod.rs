//! Nnsacf_NSAC (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29536_Nnsacf_NSAC.yaml`.
//!
//! Specification: 3GPP TS 29.536 V20.1.0; 5G System; Network Slice Admission Control Services; Stage 3.
//!
//! Nnsacf_NSAC Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnsacf-nsac/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnsacf-nsac";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
