//! 3gpp-ueid (API version 1.2.0)
//!
//! Generated from `TS29522_UEId.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.5.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for UE ID service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-ueid/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "ue-id")]
pub mod client;
#[cfg(feature = "ue-id")]
pub mod ops;
#[cfg(all(feature = "ue-id", feature = "server"))]
pub mod server;
