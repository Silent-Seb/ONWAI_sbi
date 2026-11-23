//! Nmbsmf-MBSSession (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29532_Nmbsmf_MBSSession.yaml`.
//!
//! Specification: 3GPP TS 29.532 V20.0.0; 5G System; 5G Multicast-Broadcast Session Management Services; Stage 3.
//!
//! MB-SMF MBSSession Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmbsmf-mbssession/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmbsmf-mbssession";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
