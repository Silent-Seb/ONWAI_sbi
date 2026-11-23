//! Nhss_UECM (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29563_Nhss_UECM.yaml`.
//!
//! Specification: 3GPP TS 29.563 HSS Services for Interworking With UDM, version 20.0.0
//!
//! HSS UE Context Management.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-uecm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-uecm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
