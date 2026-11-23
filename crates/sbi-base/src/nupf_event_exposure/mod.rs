//! UPF Event Exposure Service (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29564_Nupf_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.564 V20.1.0; 5G System; User Plane Function Services; Stage 3.
//!
//! UPF Event Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nupf-ee/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nupf-ee";

#[cfg(feature = "nupf-event-exposure")]
pub mod client;
#[cfg(feature = "nupf-event-exposure")]
pub mod ops;
#[cfg(all(feature = "nupf-event-exposure", feature = "server"))]
pub mod server;
