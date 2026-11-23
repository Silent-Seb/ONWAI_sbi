//! Ngmlc_Location (API version 1.4.0-alpha.2)
//!
//! Generated from `TS29515_Ngmlc_Location.yaml`.
//!
//! Specification: 3GPP TS 29.515 V20.1.0; 5G System; Gateway Mobile Location Services; Stage 3
//!
//! GMLC Location Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ngmlc-loc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ngmlc-loc";

#[cfg(feature = "ngmlc-location")]
pub mod client;
#[cfg(feature = "ngmlc-location")]
pub mod ops;
#[cfg(all(feature = "ngmlc-location", feature = "server"))]
pub mod server;
