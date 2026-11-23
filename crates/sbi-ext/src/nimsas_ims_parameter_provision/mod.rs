//! IMS AS ImsParameterProvision Service (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29175_Nimsas_ImsParameterProvision.yaml`.
//!
//! Specification: 3GPP TS 29.175 V20.0.0; IP Multimedia Subsystem; IP Multimedia Subsystem (IMS) Application Server (AS) Services; Stage 3
//!
//! Nimsas_ImsParameterProvision Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nimsas-ipp/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nimsas-ipp";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
