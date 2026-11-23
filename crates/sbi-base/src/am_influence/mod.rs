//! AMInfluence (API version 1.2.1)
//!
//! Generated from `TS29522_AMInfluence.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.6.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! AMInfluence API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-am-influence/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "am-influence")]
pub mod client;
#[cfg(feature = "am-influence")]
pub mod ops;
#[cfg(all(feature = "am-influence", feature = "server"))]
pub mod server;
