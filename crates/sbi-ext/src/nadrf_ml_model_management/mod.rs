//! Nadrf_MLModelManagement (API version 1.1.0)
//!
//! Generated from `TS29575_Nadrf_MLModelManagement.yaml`.
//!
//! Specification: 3GPP TS 29.575 V19.5.0; 5G System; Analytics Data Repository Services; Stage 3.
//!
//! ADRF ML Model Management Service.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nadrf-mlmodelmanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nadrf-mlmodelmanagement";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
