//! MF Media Resource Management (MRM) Service (API version 1.2.0-alpha.2)
//!
//! Generated from `TS29176_Nmf_MRM.yaml`.
//!
//! Specification: 3GPP TS 29.176 V20.1.0; IP Multimedia Subsystem (IMS); Media Function (MF) Services; Stage 3.
//!
//! MF Media Resource Management (MRM) Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmf-mrm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmf-mrm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
