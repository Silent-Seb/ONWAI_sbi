//! Nmfaf_3daDataManagement (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29576_Nmfaf_3daDataManagement.yaml`.
//!
//! Specification: 3GPP TS 29.576 V20.1.0; 5G System; Messaging Framework Adaptor Services; Stage 3.
//!
//! MFAF 3GPP DCCF Adaptor (3DA) Data Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nmfaf-3dadatamanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nmfaf-3dadatamanagement";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
