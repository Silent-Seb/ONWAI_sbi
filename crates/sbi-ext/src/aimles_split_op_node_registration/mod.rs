//! AIMLES_SplitOpNodeRegistration (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29482_AIMLES_SplitOpNodeRegistration.yaml`.
//!
//! Specification: 3GPP TS 29.482 v20.0.0; Artificial Intelligence Machine Learning Enablement (AIMLE) Services; Stage 3.
//!
//! API for AIMLES Split Operation Node Register Configurations.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/aimles-sonreg/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
