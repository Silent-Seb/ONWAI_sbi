//! Nnwdaf_RoamingAnalytics (API version 1.2.0-alpha.2)
//!
//! Generated from `TS29520_Nnwdaf_RoamingAnalytics.yaml`.
//!
//! Specification: 3GPP TS 29.520 V20.1.0; 5G System; Network Data Analytics Services.
//!
//! Nnwdaf_RoamingAnalytics API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnwdaf-roaminganalytics/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnwdaf-roaminganalytics";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
