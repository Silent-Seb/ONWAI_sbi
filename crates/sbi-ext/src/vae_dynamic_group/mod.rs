//! VAE_DynamicGroup (API version 1.3.0)
//!
//! Generated from `TS29486_VAE_DynamicGroup.yaml`.
//!
//! Specification: 3GPP TS 29.486 V19.4.0 V2X Application Enabler (VAE) Services
//!
//! VAE_Dynamic_Group Service
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/vae-dynamic-group/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
