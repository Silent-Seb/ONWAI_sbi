//! Mas_Configuration_ContentPreparationTemplates (API version 1.0.1)
//!
//! Generated from `TS26512_Mas_Configuration_ContentPreparationTemplates.yaml`.
//!
//! Specification: TS 26.512 V18.6.0; 5G Media Streaming (5GMS); Protocols
//!
//! 5GMS AS Configuration API: Content Preparation Templates
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-mas-configuration/v3";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "content-preparation-template_enumerate";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
