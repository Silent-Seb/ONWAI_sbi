//! Nnef_EventExposure (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29591_Nnef_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.591 V20.1.0; 5G System; Network Exposure Function Southbound Services; Stage 3.
//!
//! NEF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-eventexposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-eventexposure";

#[cfg(feature = "nnef-event-exposure")]
pub mod client;
#[cfg(feature = "nnef-event-exposure")]
pub mod ops;
#[cfg(all(feature = "nnef-event-exposure", feature = "server"))]
pub mod server;
