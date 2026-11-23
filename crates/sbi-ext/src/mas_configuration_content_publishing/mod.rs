//! Mas_Configuration_ContentPublishing (API version 1.1.0)
//!
//! Generated from `TS26512_Mas_Configuration_ContentPublishing.yaml`.
//!
//! Specification: TS 26.512 V19.0.0; 5G Media Streaming (5GMS); Protocols
//!
//! 5GMS AS Configuration API: Content Publishing
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-mas-configuration/v3";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "content-publishing-configuration_enumerate";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
