//! 3gpp-ecr-control (API version 1.2.0)
//!
//! Generated from `TS29122_ECRControl.yaml`.
//!
//! Specification: 3GPP TS 29.122 V17.6.0 T8 reference point for Northbound APIs
//!
//! API for enhanced converage restriction control.
//! © 2022, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-ecr-control/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
