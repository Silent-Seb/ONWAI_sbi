//! Nmbsmf_TMGI (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29532_Nmbsmf_TMGI.yaml`.
//!
//! Specification: 3GPP TS 29.532 V20.0.0; 5G System; 5G Multicast-Broadcast Session Management Services; Stage 3.
//!
//! MB-SMF TMGI Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmbsmf-tmgi/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmbsmf-tmgi";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
