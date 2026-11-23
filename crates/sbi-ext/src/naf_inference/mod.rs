//! Naf_Inference (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29530_Naf_Inference.yaml`.
//!
//! Specification: 3GPP TS 29.530 V20.1.0; 5G System; Application Function Artificial Intelligence/Machine Learning (AI/ML) Services.
//!
//! Naf_Inference API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naf-inference/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "naf-inference";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
