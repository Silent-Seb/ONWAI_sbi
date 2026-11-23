//! Npcf_UEPolicyControl (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29525_Npcf_UEPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.525 V20.1.0; 5G System; UE Policy Control Service.
//!
//! UE Policy Control Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-ue-policy-control/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-ue-policy-control";

#[cfg(feature = "npcf-ue-policy-control")]
pub mod client;
#[cfg(feature = "npcf-ue-policy-control")]
pub mod ops;
#[cfg(all(feature = "npcf-ue-policy-control", feature = "server"))]
pub mod server;
