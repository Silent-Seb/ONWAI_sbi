//! Npcf_MBSPolicyAuthorization API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29537_Npcf_MBSPolicyAuthorization.yaml`.
//!
//! Specification: 3GPP TS 29.537 V20.0.0; 5G System; Multicast/Broadcast Policy Control Services.
//!
//! MBS Policy Authorization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-mbspolicyauth/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-mbspolicyauth";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
