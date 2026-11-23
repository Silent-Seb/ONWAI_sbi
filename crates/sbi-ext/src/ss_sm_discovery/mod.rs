//! SM Server Spatial Maps and SMAS Discovery Service (API version 1.0.1)
//!
//! Generated from `TS29437_SS_SmDiscovery.yaml`.
//!
//! Specification: 3GPP TS 29.437 V19.1.0; Service Enabler Architecture Layer for Verticals (SEAL); Metaverse Enablement Services; Stage 3.
//!
//! Spatial Maps and SMAS Discovery Service.
//! ©2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ssm-disc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
