//! 3gpp-as-session-with-qos (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29122_AsSessionWithQoS.yaml`.
//!
//! Specification: 3GPP TS 29.122 V20.0.0 T8 reference point for Northbound APIs
//!
//! API for setting us an AS session with required QoS.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-as-session-with-qos/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "as-session-with-qo-s")]
pub mod client;
#[cfg(feature = "as-session-with-qo-s")]
pub mod ops;
#[cfg(all(feature = "as-session-with-qo-s", feature = "server"))]
pub mod server;
