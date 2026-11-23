//! Machine Learning Federated Learning Events Service (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29482_MLR_FLEvents.yaml`.
//!
//! Specification: 3GPP TS 29.482 v20.1.0; Service Enabler Architecture Layer for Verticals (SEAL); Artificial Intelligence Machine Learning Enablement (AIMLE) Services; Stage 3.
//!
//! ML Repository provides a service consumer to create/update/delete an MLR FL Events
//! Subscription and receive MLR FL Events Notifications.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/mlr-fle/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
