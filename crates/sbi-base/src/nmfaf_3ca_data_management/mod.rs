//! Nmfaf_3caDataManagement (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29576_Nmfaf_3caDataManagement.yaml`.
//!
//! Specification: 3GPP TS 29.576 V20.1.0; 5G System; Messaging Framework Adaptor Services; Stage 3.
//!
//! MFAF 3GPP Consumer Adaptor (3CA) Data Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmfaf-3cadatamanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmfaf-3cadatamanagement";

#[cfg(feature = "nmfaf-3ca-data-management")]
pub mod client;
#[cfg(feature = "nmfaf-3ca-data-management")]
pub mod ops;
#[cfg(all(feature = "nmfaf-3ca-data-management", feature = "server"))]
pub mod server;
