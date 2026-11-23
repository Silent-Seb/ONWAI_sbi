//! 3gpp-5glan-pp (API version 1.3.0)
//!
//! Generated from `TS29522_5GLANParameterProvision.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.5.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for 5G LAN Parameter Provision.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-5glan-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "5-glan-parameter-provision")]
pub mod client;
#[cfg(feature = "5-glan-parameter-provision")]
pub mod ops;
#[cfg(all(feature = "5-glan-parameter-provision", feature = "server"))]
pub mod server;
