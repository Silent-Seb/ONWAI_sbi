//! 3gpp-data-reporting-provisioning (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29522_DataReportingProvisioning.yaml`.
//!
//! Specification: 3GPP TS 29.522 V20.0.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for 3GPP Data Reporting and Provisioning.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-data-reporting-provisioning/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
