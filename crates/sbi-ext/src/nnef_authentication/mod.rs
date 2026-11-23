//! Nnef_Authentication (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29256_Nnef_Authentication.yaml`.
//!
//! Specification: 3GPP TS 29.256 V20.0.0; 5G System;Uncrewed Aerial Systems Network Function (UAS-NF); Aerial Management Services; Stage 3
//!
//! NEF Auth Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-authentication/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-authentication";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
