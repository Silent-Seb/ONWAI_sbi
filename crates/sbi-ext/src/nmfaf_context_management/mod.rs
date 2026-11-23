//! Nmfaf_ContextManagement (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29576_Nmfaf_ContextManagement.yaml`.
//!
//! Specification: 3GPP TS 29.576 V20.1.0; 5G System; Messaging Framework Adaptor Services; Stage 3.
//!
//! MFAF Context Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmfaf-contextmanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmfaf-contextmanagement";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
