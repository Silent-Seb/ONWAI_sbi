//! Npcf_AMPolicyControl (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29507_Npcf_AMPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.507 V20.1.0; 5G System; Access and Mobility Policy Control Service.
//!
//! Access and Mobility Policy Control Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-am-policy-control/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-am-policy-control";

#[cfg(feature = "npcf-am-policy-control")]
pub mod client;
#[cfg(feature = "npcf-am-policy-control")]
pub mod ops;
#[cfg(all(feature = "npcf-am-policy-control", feature = "server"))]
pub mod server;
