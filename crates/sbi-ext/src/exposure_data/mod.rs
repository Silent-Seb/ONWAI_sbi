//! Unified Data Repository Service API file for structured data for exposure (API version -)
//!
//! Generated from `TS29519_Exposure_Data.yaml`.
//!
//! Specification: 3GPP TS 29.519 V20.0.0; 5G System; Usage of the Unified Data Repository Service for Policy Data, Application Data and Structured Data for Exposure.
//!
//! The API version is defined in 3GPP TS 29.504
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudr-dr/v2";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudr-dr";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
