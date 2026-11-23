//! SEALDD Server Data Transmission Service (API version 1.2.0-alpha.2)
//!
//! Generated from `TS29548_SDD_Transmission.yaml`.
//!
//! Specification: 3GPP TS 29.548 V20.1.0; Service Enabler Architecture Layer for Verticals (SEAL); SEAL Data Delivery (SEALDD) Server Services; Stage 3.
//!
//! SEALDD Server Data Transmission Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/sdd-trans/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
