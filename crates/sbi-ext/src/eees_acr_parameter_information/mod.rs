//! EES ACR Parameters Information Service (API version 1.0.0)
//!
//! Generated from `TS29558_Eees_ACRParameterInformation.yaml`.
//!
//! Specification: 3GPP TS 29.558 V18.6.0; Enabling Edge Applications; Application Programming Interface (API) specification; Stage 3.
//!
//! EES ACR Parameters Information Service.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/eees-acr-param/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
