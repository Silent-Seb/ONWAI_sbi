//! SM Server Data Source Registration and Notification Service (API version 2.1.0-alpha.1)
//!
//! Generated from `TS24550_SS_SmDataSourceRegistration.yaml`.
//!
//! Specification: 3GPP TS 24.550 V20.1.0; Digital asset, Spatial mapping and Spatial anchors server - Service Enabler Architecture Layer for Verticals (SEAL); Stage 3.
//!
//! API for Data Source Registration and Notification Service.
//! ©2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/sm_smds/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
