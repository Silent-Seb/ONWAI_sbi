//! EES EEL Managed ACR Service (API version 1.2.0)
//!
//! Generated from `TS29558_Eees_EELManagedACR.yaml`.
//!
//! Specification: 3GPP TS 29.558 V19.5.0; Enabling Edge Applications; Application Programming Interface (API) specification; Stage 3.
//!
//! EES EEL Managed ACR Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/eees-eel-acr/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
