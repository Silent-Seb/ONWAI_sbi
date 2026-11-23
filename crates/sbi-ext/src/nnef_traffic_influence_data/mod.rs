//! Nnef_TrafficInfluenceData (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29591_Nnef_TrafficInfluenceData.yaml`.
//!
//! Specification: 3GPP TS 29.591 V20.0.0; 5G System; Network Exposure Function Southbound Services; Stage 3.
//!
//! NEF Traffic Influence Data Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-traffic-influence-data/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-traffic-influence-data";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
