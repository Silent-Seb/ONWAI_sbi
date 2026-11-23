//! Namf_EventExposure (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29518_Namf_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.518 V20.0.0; 5G System; Access and Mobility Management Services
//!
//! AMF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/namf-evts/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "namf-evts";

#[cfg(feature = "namf-event-exposure")]
pub mod client;
#[cfg(feature = "namf-event-exposure")]
pub mod ops;
#[cfg(all(feature = "namf-event-exposure", feature = "server"))]
pub mod server;
