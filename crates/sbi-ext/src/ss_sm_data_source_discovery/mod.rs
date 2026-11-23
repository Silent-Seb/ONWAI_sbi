//! SM Server SM Data Source Discovery (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29437_SS_SmDataSourceDiscovery.yaml`.
//!
//! Specification: 3GPP TS 29.437 V20.0.0; Service Enabler Architecture Layer for Verticals (SEAL); Metaverse Enablement Services; Stage 3.
//!
//! API for SM Server SM Data Source Discovery.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ssm-dsdisc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
