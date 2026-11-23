//! AIMLE Server ML Model Management (API version 1.0.1)
//!
//! Generated from `TS29482_MLR_MLModelManagement.yaml`.
//!
//! Specification: 3GPP TS 29.482 V19.1.0; Service Enabler Architecture Layer for Verticals (SEAL); Artificial Intelligence Machine Learning Enablement (AIMLE) Services; Stage 3.
//!
//! AIMLE Server ML Model Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/mlr-mlmm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
