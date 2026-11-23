//! Npcf_EventExposure (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29523_Npcf_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.523 V20.1.0; 5G System; Policy Control Event Exposure Service; Stage 3.
//!
//! PCF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-eventexposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-eventexposure";

#[cfg(feature = "npcf-event-exposure")]
pub mod client;
#[cfg(feature = "npcf-event-exposure")]
pub mod ops;
#[cfg(all(feature = "npcf-event-exposure", feature = "server"))]
pub mod server;
