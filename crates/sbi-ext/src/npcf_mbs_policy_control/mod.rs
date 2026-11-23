//! Npcf_MBSPolicyControl API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29537_Npcf_MBSPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.537 V20.0.0; 5G System; Multicast/Broadcast Policy Control Services.
//!
//! MBS Policy Control Service
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-mbspolicycontrol/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-mbspolicycontrol";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
