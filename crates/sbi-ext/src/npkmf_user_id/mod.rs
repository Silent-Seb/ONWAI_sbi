//! Npkmf_ResolveRemoteUserId (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29559_Npkmf_UserId.yaml`.
//!
//! Specification: 3GPP TS 29.559 V20.0.0; 5G System; 5G ProSe Anchor Services; Stage 3.
//!
//! PKMF Resolve Remote User Id Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npkmf-userid/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npkmf-userid";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
