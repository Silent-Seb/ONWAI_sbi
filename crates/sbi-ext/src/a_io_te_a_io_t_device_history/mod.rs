//! AIoTE_AIoTDeviceHistory Service (API version 1.0.0-alpha.1)
//!
//! Generated from `TS29568_AIoTE_AIoTDeviceHistory.yaml`.
//!
//! Specification: 3GPP TS 29.568 v0.1.0; Ambient IoT enablement (AIoTE) Services; Stage 3.
//!
//! API for AIoTE_AIoTDeviceHistory service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/aiote-history/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
