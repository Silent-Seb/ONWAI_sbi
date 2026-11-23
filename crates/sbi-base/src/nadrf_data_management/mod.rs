//! Nadrf_DataManagement (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29575_Nadrf_DataManagement.yaml`.
//!
//! Specification: 3GPP TS 29.575 V20.1.0; 5G System; Analytics Data Repository Services; Stage 3.
//!
//! ADRF Data Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nadrf-datamanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nadrf-datamanagement";

#[cfg(feature = "nadrf-data-management")]
pub mod client;
#[cfg(feature = "nadrf-data-management")]
pub mod ops;
#[cfg(all(feature = "nadrf-data-management", feature = "server"))]
pub mod server;
