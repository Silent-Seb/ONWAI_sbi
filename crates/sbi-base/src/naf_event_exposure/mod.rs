//! Naf_EventExposure (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29517_Naf_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.517 V20.1.0; 5G System; Application Function Event Exposure Service; Stage 3.
//!
//! AF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/naf-eventexposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "naf-event-exposure")]
pub mod client;
#[cfg(feature = "naf-event-exposure")]
pub mod ops;
#[cfg(all(feature = "naf-event-exposure", feature = "server"))]
pub mod server;
