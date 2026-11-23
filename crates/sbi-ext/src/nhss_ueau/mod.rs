//! NhssUEAU (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29563_Nhss_UEAU.yaml`.
//!
//! Specification: 3GPP TS 29.563 HSS Services for Interworking With UDM, version 20.0.0
//!
//! HSS UE Authentication Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-ueau/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-ueau";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
