//! SEPP Telescopic FQDN Mapping API (API version 1.3.1)
//!
//! Generated from `TS29573_SeppTelescopicFqdnMapping.yaml`.
//!
//! Specification: 3GPP TS 29.573 V19.6.0; 5G System; Public Land Mobile Network (PLMN) Interconnection; Stage 3
//!
//! SEPP Telescopic FQDN Mapping Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsepp-telescopic/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
