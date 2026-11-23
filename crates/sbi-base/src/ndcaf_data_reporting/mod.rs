//! Ndcaf_DataReporting (API version 2.2.0)
//!
//! Generated from `TS26532_Ndcaf_DataReporting.yaml`.
//!
//! Specification: TS 26.532 V19.1.0; Data Collection and Reporting; Protocols and Formats
//!
//! Data Collection AF: Data Collection and Reporting Configuration API and Data Reporting API
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-ndcaf_data-reporting/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "ndcaf-data-reporting")]
pub mod client;
#[cfg(feature = "ndcaf-data-reporting")]
pub mod ops;
#[cfg(all(feature = "ndcaf-data-reporting", feature = "server"))]
pub mod server;
