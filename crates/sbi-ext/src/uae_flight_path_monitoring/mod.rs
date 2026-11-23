//! UAE Server Flight Path Monitoring Service (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29257_UAE_FlightPathMonitoring.yaml`.
//!
//! Specification: 3GPP TS 29.257 V20.1.0; Application layer support for Uncrewed Aerial System (UAS); UAS Application Enabler (UAE) Server Services; Stage 3.
//!
//! UAE Server Flight Path Monitoring Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/uae-fpm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
