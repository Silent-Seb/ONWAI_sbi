//! 3gpp-service-parameter (API version 1.3.1)
//!
//! Generated from `TS29522_ServiceParameter.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.6.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for AF service paramter
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-service-parameter/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "service-parameter")]
pub mod client;
#[cfg(feature = "service-parameter")]
pub mod ops;
#[cfg(all(feature = "service-parameter", feature = "server"))]
pub mod server;
