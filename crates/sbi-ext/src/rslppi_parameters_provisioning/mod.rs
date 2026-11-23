//! 3gpp-rslppi-pp (API version 1.0.0)
//!
//! Generated from `TS29522_RSLPPIParametersProvisioning.yaml`.
//!
//! Specification: 3GPP TS 29.522 V18.6.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for RSLPPI Parameters Provisioning.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-rslppi-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
