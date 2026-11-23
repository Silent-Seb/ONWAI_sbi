//! EIF Event Exposure Service (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29566_Neif_EventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.566 V20.1.0; 5G System; Energy Information Function Services; Stage 3.
//!
//! API for the Neif_EventExposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/neif-ee/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "neif-ee";

#[cfg(feature = "neif-event-exposure")]
pub mod client;
#[cfg(feature = "neif-event-exposure")]
pub mod ops;
#[cfg(all(feature = "neif-event-exposure", feature = "server"))]
pub mod server;
