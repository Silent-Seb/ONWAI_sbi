//! SS_ADAE_UeRatConnectivityAnalytics (API version 1.0.0)
//!
//! Generated from `TS29549_SS_ADAE_UeRatConnectivityAnalytics.yaml`.
//!
//! Specification: 3GPP TS 29.549 V19.5.0 Service Enabler Architecture Layer for Verticals (SEAL); Application Programming Interface (API) specification; Stage 3.
//!
//! API for ADAE UE RAT Connectivity Analytics service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ss-adae-uerat/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
