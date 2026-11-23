//! UAE Server C2 Operation Mode Management Service (API version 1.2.0)
//!
//! Generated from `TS29257_UAE_C2OperationModeManagement.yaml`.
//!
//! Specification: 3GPP TS 29.257 V19.5.0; Application layer support for Uncrewed Aerial System (UAS); UAS Application Enabler (UAE) Server Services; Stage 3.
//!
//! UAE Server C2 Operation Mode Management Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/uae-c2opmode-mngt/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
