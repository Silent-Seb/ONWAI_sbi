//! Nnef_VFLInference (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29591_Nnef_VFLInference.yaml`.
//!
//! Specification: 3GPP TS 29.591 V20.1.0; 5G System; Network Exposure Function Southbound Services; Stage 3.
//!
//! API for Nnef_VFLInference Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-vfl-inference/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-vfl-inference";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
