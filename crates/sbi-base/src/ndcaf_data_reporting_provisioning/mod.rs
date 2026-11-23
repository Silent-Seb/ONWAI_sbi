//! Ndcaf_DataReportingProvisioning (API version 2.0.1)
//!
//! Generated from `TS26532_Ndcaf_DataReportingProvisioning.yaml`.
//!
//! Specification: TS 26.532 V18.5.0; Data Collection and Reporting; Protocols and Formats
//!
//! Data Collection AF: Provisioning Sessions API
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-ndcaf_data-reporting-provisioning/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "ndcaf-data-reporting-provisioning")]
pub mod client;
#[cfg(feature = "ndcaf-data-reporting-provisioning")]
pub mod ops;
#[cfg(all(feature = "ndcaf-data-reporting-provisioning", feature = "server"))]
pub mod server;
