//! Nudsf_DataRepository (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29598_Nudsf_DataRepository.yaml`.
//!
//! Specification: 3GPP TS 29.598 UDSF Services, V20.0.0.
//!
//! Nudsf Data Repository Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudsf-dr/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudsf-dr";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
