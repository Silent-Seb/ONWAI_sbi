//! UAE Server Flight Route Support Service (API version 1.0.0)
//!
//! Generated from `TS29257_UAE_FlightRouteSupport.yaml`.
//!
//! Specification: 3GPP TS 29.257 V19.5.0; Application layer support for Uncrewed Aerial System (UAS); UAS Application Enabler (UAE) Server Services; Stage 3.
//!
//! UAE Server Flight Route Support Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/uae-frs/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
