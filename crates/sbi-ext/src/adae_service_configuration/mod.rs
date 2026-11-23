//! ADAE_ServiceConfiguration (API version 1.1.0)
//!
//! Generated from `TS24559_ADAE_ServiceConfiguration.yaml`.
//!
//! Specification: 3GPP TS 24.559 V19.4.0 Application Data Analytics Enablement Service; Stage 3.
//!
//! API for ADAE service configuration.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/adae-sc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
