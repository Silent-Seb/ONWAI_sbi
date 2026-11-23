//! UPF GET UE Private IP address and Identifiers Service (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29564_Nupf_GetUEPrivateIPaddrAndIdentifiers.yaml`.
//!
//! Specification: 3GPP TS 29.564 V20.0.0; 5G System; 5G System; User Plane Function Services; Stage 3
//!
//! Nupf_GetUEPrivateIPaddrAndIdentifiers Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nupf-gueip/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nupf-gueip";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
