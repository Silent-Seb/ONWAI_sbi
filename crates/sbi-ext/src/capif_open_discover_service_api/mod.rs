//! CAPIF_Open_Discover_Service_API (API version 1.0.0)
//!
//! Generated from `TS29222_CAPIF_Open_Discover_Service_API.yaml`.
//!
//! Specification: 3GPP TS 29.222 V19.5.0; Common API Framework for 3GPP Northbound APIs
//!
//! API for open discovery of service APIs.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/open-api-disc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
