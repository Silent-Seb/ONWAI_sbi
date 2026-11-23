//! 3gpp-traffic-influence (API version 1.4.1)
//!
//! Generated from `TS29522_TrafficInfluence.yaml`.
//!
//! Specification: 3GPP TS 29.522 V19.6.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for AF traffic influence
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-traffic-influence/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "traffic-influence")]
pub mod client;
#[cfg(feature = "traffic-influence")]
pub mod ops;
#[cfg(all(feature = "traffic-influence", feature = "server"))]
pub mod server;
