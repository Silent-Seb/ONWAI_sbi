//! LMF Location (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29572_Nlmf_Location.yaml`.
//!
//! Specification: 3GPP TS 29.572 V20.1.0; 5G System; Location Management Services; Stage 3
//!
//! LMF Location Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nlmf-loc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nlmf-loc";

#[cfg(feature = "nlmf-location")]
pub mod client;
#[cfg(feature = "nlmf-location")]
pub mod ops;
#[cfg(all(feature = "nlmf-location", feature = "server"))]
pub mod server;
