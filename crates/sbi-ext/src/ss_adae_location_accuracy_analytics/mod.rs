//! SS_ADAE_LocationAccuracyAnalytics (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29549_SS_ADAE_LocationAccuracyAnalytics.yaml`.
//!
//! Specification: 3GPP TS 29.549 V20.0.0 Service Enabler Architecture Layer for Verticals (SEAL); Application Programming Interface (API) specification; Stage 3.
//!
//! API for ADAE location accuracy performance analytics service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ss-adae-laa/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
