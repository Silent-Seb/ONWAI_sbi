//! Nsmf_EventExposure (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29508_Nsmf_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.508 V20.1.0; 5G System; Session Management Event Exposure Service.
//!
//! Session Management Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsmf-event-exposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nsmf-event-exposure";

#[cfg(feature = "nsmf-event-exposure")]
pub mod client;
#[cfg(feature = "nsmf-event-exposure")]
pub mod ops;
#[cfg(all(feature = "nsmf-event-exposure", feature = "server"))]
pub mod server;
