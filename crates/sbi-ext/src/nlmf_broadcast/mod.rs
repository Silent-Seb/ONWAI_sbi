//! LMF Broadcast (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29572_Nlmf_Broadcast.yaml`.
//!
//! Specification: 3GPP TS 29.572 V20.0.0; 5G System; Location Management Services; Stage 3
//!
//! LMF Broadcast Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nlmf-broadcast/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
