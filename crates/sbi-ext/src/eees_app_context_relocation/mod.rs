//! Eees Application Context Relocation Service (API version 1.3.0-alpha.1)
//!
//! Generated from `TS24558_Eees_AppContextRelocation.yaml`.
//!
//! Specification: 3GPP TS 24.558 V20.0.0; Enabling Edge Applications; Protocol specification; Stage 3.
//!
//! Eees Application Context Relocation Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/eees-appctxtreloc/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "eees-appctxtreloc";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
