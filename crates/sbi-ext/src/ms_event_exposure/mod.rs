//! 3gpp-ms-event-exposure (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29522_MSEventExposure.yaml`.
//!
//! Specification: 3GPP TS 29.522 V20.1.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for Media Streaming Event Exposure.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-ms-event-exposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
