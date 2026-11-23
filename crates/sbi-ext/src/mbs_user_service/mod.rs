//! 3gpp-mbs-us (API version 1.1.0)
//!
//! Generated from `TS29522_MBSUserService.yaml`.
//!
//! Specification: 3GPP TS 29.522 V18.6.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for MBS User Service.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-mbs-us/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
