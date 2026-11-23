//! Nmbstf-distsession (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29581_Nmbstf_DistSession.yaml`.
//!
//! Specification: 3GPP TS 29.581 V20.0.0; 5G System; MBSDistribution Service.
//!
//! MBSTF Distribution Session Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmbstf-distsession/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmbstf-distsession";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
