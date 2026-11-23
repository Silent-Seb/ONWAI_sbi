//! Nslpkmf_Discovery API (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29586_Nslpkmf_Discovery.yaml`.
//!
//! Specification: 3GPP TS 29.586 V20.0.0; 5G System; SideLink Positioning Key Management Services; Stage 3.
//!
//! Nslpkmf_Discovery Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/Nslpkmf-discovery/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "Nslpkmf-discovery";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
