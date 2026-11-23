//! Aimlec_FLGroupIndication (API version 1.0.2)
//!
//! Generated from `TS24560_Aimlec_FLGroupIndication.yaml`.
//!
//! Specification: 3GPP TS 24.560 V19.1.0; Artificial Intelligence / Machine Learning (AIML) Services – Service enabler Architecture Layer for Verticals (SEAL) Protocol Specification; Stage 3.
//!
//! API for AIMLE Client Federated Learning Group Indication Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/aimlec-flgi/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
