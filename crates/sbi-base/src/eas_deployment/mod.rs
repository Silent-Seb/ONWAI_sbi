//! 3gpp-eas-deployment (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29522_EASDeployment.yaml`.
//!
//! Specification: 3GPP TS 29.522 V20.0.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for AF provisioned EAS Deployment.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-eas-deployment/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "eas-deployment")]
pub mod client;
#[cfg(feature = "eas-deployment")]
pub mod ops;
#[cfg(all(feature = "eas-deployment", feature = "server"))]
pub mod server;
