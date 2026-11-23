//! 3gpp-acs-pp (API version 1.1.2)
//!
//! Generated from `TS29522_ACSParameterProvision.yaml`.
//!
//! Specification: 3GPP TS 29.522 V17.8.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for 5G ACS Parameter Provision.
//! © 2022, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-acs-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
