//! VAE Server V2P Application Requirement Service (API version 1.1.0)
//!
//! Generated from `TS29486_VAE_V2PApplicationRequirement.yaml`.
//!
//! Specification: 3GPP TS 29.486 V18.3.0 V2X Application Enabler (VAE) Services
//!
//! API for VAE Server V2P Application Requirement Service
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/vae-v2P-app-req/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
