//! SEALDD Server Data Transmission Quality Measurement Service (API version 1.1.0)
//!
//! Generated from `TS29548_SDD_TransmissionQualityMeasurement.yaml`.
//!
//! Specification: 3GPP TS 29.548 V19.5.0; Service Enabler Architecture Layer for Verticals (SEAL); SEAL Data Delivery (SEALDD) Server Services; Stage 3.
//!
//! SEALDD Server Data Transmission Quality Measurement Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/sdd-tqm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
