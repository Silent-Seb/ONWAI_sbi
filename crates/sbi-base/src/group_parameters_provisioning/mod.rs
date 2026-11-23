//! 3gpp-grp-pp (API version 1.1.0)
//!
//! Generated from `TS29522_GroupParametersProvisioning.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.5.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for Group Parameters Provisioning.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-grp-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "group-parameters-provisioning")]
pub mod client;
#[cfg(feature = "group-parameters-provisioning")]
pub mod ops;
#[cfg(all(feature = "group-parameters-provisioning", feature = "server"))]
pub mod server;
