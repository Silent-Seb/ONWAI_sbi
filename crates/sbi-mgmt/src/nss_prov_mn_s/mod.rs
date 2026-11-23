//! Network Slice Subnet Provisioning MnS (API version 18.6.0)
//!
//! Generated from `TS28531_NSSProvMnS.yaml`.
//!
//! Specification: 3GPP TS 28.531; Provisioning
//!
//! OAS 3.0.1 definition of the Network Slice Suubnet Provisioning MnS © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/NSSProvMnS/{MnSVersion}";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
