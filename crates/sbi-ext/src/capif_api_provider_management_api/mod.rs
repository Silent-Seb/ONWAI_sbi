//! CAPIF_API_Provider_Management_API (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29222_CAPIF_API_Provider_Management_API.yaml`.
//!
//! Specification: 3GPP TS 29.222 V20.1.0 Common API Framework for 3GPP Northbound APIs
//!
//! API for API provider domain functions management.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/api-provider-management/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
