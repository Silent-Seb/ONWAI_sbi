//! 3gpp-cp-parameter-provisioning (API version 1.4.0)
//!
//! Generated from `TS29122_CpProvisioning.yaml`.
//!
//! Specification: 3GPP TS 29.122 V19.5.0 T8 reference point for Northbound APIs
//!
//! API for provisioning communication pattern parameters.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-cp-parameter-provisioning/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "cp-provisioning")]
pub mod client;
#[cfg(feature = "cp-provisioning")]
pub mod ops;
#[cfg(all(feature = "cp-provisioning", feature = "server"))]
pub mod server;
