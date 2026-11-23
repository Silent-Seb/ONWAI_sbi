//! Nhss_PP (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29563_Nhss_PP.yaml`.
//!
//! Specification: 3GPP TS 29.563 Unified Data Management Services, version 20.0.0
//!
//! Nhss Parameter Provision Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-pp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-pp";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
