//! Nudr_DataRepository API OpenAPI file (API version 2.5.0-alpha.2)
//!
//! Generated from `TS29504_Nudr_DR.yaml`.
//!
//! Specification: 3GPP TS 29.504 V20.1.0; 5G System; Unified Data Repository Services; Stage 3
//!
//! Unified Data Repository Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudr-dr/v2";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudr-dr";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
