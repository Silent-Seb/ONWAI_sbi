//! Nhss_gbaSDM (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29562_Nhss_gbaSDM.yaml`.
//!
//! Specification: 3GPP TS 29.562 Home Subscriber Server (HSS) Services, version 20.0.0
//!
//! Nhss Subscriber Data Management Service for GBA.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-gba-sdm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-gba-sdm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
