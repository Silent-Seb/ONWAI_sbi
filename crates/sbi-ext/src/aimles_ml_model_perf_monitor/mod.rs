//! AIMLE Machine Learning Model Performance Monitor Service (API version 1.0.0)
//!
//! Generated from `TS29482_AIMLES_MLModelPerfMonitor.yaml`.
//!
//! Specification: 3GPP TS 29.482 v19.0.0; Service Enabler Architecture Layer for Verticals (SEAL); Artificial Intelligence Machine Learning Enablement (AIMLE) Services; Stage 3.
//!
//! AIMLE Server provides a service consumer to create/update/delete an AIMLES ML Model Performance
//! Monitor Subscription and receive AIMLES ML Model Performance Monitor Notifications.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/aimles-mlmpm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
