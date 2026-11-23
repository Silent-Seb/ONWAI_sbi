//! Nsoraf_SOR (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29550_Nsoraf_SOR.yaml`.
//!
//! Specification: 3GPP TS 29.550 V20.0.0; Steering Of Roaming Application Function Services.
//!
//! Nsoraf Steering Of Roaming Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsoraf-sor/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nsoraf-sor";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
