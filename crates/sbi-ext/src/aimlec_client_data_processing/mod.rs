//! Aimlec_ClientDataProcessing (API version 1.1.0-alpha.1)
//!
//! Generated from `TS24560_Aimlec_ClientDataProcessing.yaml`.
//!
//! Specification: 3GPP TS 24.560 V20.0.0; Artificial Intelligence / Machine Learning (AIML) Services – Service Enabler Architecture Layer for Verticals (SEAL); Protocol Specification; Stage 3.
//!
//! API for Transfer Learning (TL) Enablement Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/aimlec-data-proc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
