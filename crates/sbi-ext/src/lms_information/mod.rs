//! LMS_Information (API version 1.0.0)
//!
//! Generated from `TS24283_Lms_Information.yaml`.
//!
//! Specification: 3GPP TS 24.283 V19.1.0; Mission Critical Location Management (MCLoc).
//!
//! API for Requesting and subscribing on Location Information from LMS Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/lms-information/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
