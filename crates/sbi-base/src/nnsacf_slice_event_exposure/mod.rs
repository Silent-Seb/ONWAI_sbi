//! Nnsacf_SliceEventExposure (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29536_Nnsacf_SliceEventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.536 V20.0.0; 5G System; Network Slice Admission Control Services; Stage 3.
//!
//! Nnsacf_SliceEventExposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnsacf-slice-ee/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnsacf-slice-ee";

#[cfg(feature = "nnsacf-slice-event-exposure")]
pub mod client;
#[cfg(feature = "nnsacf-slice-event-exposure")]
pub mod ops;
#[cfg(all(feature = "nnsacf-slice-event-exposure", feature = "server"))]
pub mod server;
