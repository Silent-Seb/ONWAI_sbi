//! Ndccf_ContextManagement (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29574_Ndccf_ContextManagement.yaml`.
//!
//! Specification: 3GPP TS 29.574 V20.1.0; 5G System; Data Collection Coordination Services; Stage 3.
//!
//! DCCF Context Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ndccf-contextmanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ndccf-contextmanagement";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
