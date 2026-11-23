//! Npcf_AMPolicyAuthorization Service API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29534_Npcf_AMPolicyAuthorization.yaml`.
//!
//! Specification: 3GPP TS 29.534 V20.0.0; 5G System; Access and Mobility Policy Authorization Service; Stage 3.
//!
//! PCF Access and Mobility Policy Authorization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-am-policyauthorization/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-am-policyauthorization";

#[cfg(feature = "npcf-am-policy-authorization")]
pub mod client;
#[cfg(feature = "npcf-am-policy-authorization")]
pub mod ops;
#[cfg(all(feature = "npcf-am-policy-authorization", feature = "server"))]
pub mod server;
