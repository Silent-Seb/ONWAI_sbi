//! Npcf_BDTPolicyControl Service API (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29554_Npcf_BDTPolicyControl.yaml`.
//!
//! Specification: 3GPP TS 29.554 V20.0.0; 5G System; Background Data Transfer Policy Control Service.
//!
//! PCF BDT Policy Control Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/npcf-bdtpolicycontrol/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "npcf-bdtpolicycontrol";

#[cfg(feature = "npcf-bdt-policy-control")]
pub mod client;
#[cfg(feature = "npcf-bdt-policy-control")]
pub mod ops;
#[cfg(all(feature = "npcf-bdt-policy-control", feature = "server"))]
pub mod server;
