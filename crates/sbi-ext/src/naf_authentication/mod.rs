//! Naf_Authentication (API version 1.2.0)
//!
//! Generated from `TS29255_Naf_Authentication.yaml`.
//!
//! Specification: 3GPP TS 29.255 V19.3.0; 5G System;Uncrewed Aerial System Service Supplier (USS) Services; Stage 3.
//!
//! AF Authentication Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naf-auth/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
