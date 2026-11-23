//! File Data Reporting MnS (API version 19.1.0)
//!
//! Generated from `TS28532_FileDataReportingMnS.yaml`.
//!
//! Specification: 3GPP TS 28.532; Generic management services
//!
//! OAS 3.0.1 definition of the File Data Reporting MnS © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/fileDataReportingMnS/{MnSVersion}";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "file-data-reporting-mn-s")]
pub mod client;
#[cfg(feature = "file-data-reporting-mn-s")]
pub mod ops;
#[cfg(all(feature = "file-data-reporting-mn-s", feature = "server"))]
pub mod server;
