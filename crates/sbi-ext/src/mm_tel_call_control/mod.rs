//! MMTel_CallControl API (API version 1.0.1)
//!
//! Generated from `TS29392_MMTel_CallControl.yaml`.
//!
//! Specification: 3GPP TS 29.392 V19.1.0; Application layer support for MMTel; MMTel Enabler Server Services; Stage 3.
//!
//! API for MMTel Enabler Server Call Control Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/mmtel-callcontrol/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
