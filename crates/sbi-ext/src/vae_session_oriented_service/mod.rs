//! VAE_SessionOrientedService (API version 1.1.0)
//!
//! Generated from `TS29486_VAE_SessionOrientedService.yaml`.
//!
//! Specification: 3GPP TS 29.486 V18.3.0 V2X Application Enabler (VAE) Services
//!
//! API for VAE_SessionOrientedService
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/vae-session-Oriented-service/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
