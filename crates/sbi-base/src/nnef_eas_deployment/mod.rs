//! Nnef_EASDeployment (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29591_Nnef_EASDeployment.yaml`.
//!
//! Specification: 3GPP TS 29.591 V20.0.0; 5G System; Network Exposure Function Southbound Services; Stage 3.
//!
//! NEF EAS Deployment service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-eas-deployment/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-eas-deployment";

#[cfg(feature = "nnef-eas-deployment")]
pub mod client;
#[cfg(feature = "nnef-eas-deployment")]
pub mod ops;
#[cfg(all(feature = "nnef-eas-deployment", feature = "server"))]
pub mod server;
