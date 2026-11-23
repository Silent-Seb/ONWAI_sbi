//! Maf_SessionHandling_NetworkAssistance (API version 1.1.0)
//!
//! Generated from `TS26510_Maf_SessionHandling_NetworkAssistance.yaml`.
//!
//! Specification: TS 26.510 V19.2.0; Media Delivery; Interactions and APIs for media session handling
//!
//! Media Delivery: Network Assistance API
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-maf-session-handling/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "network-assistance-session_create";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
