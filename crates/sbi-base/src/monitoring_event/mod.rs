//! 3gpp-monitoring-event (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29122_MonitoringEvent.yaml`.
//!
//! Specification: 3GPP TS 29.122 V20.1.0 T8 reference point for Northbound APIs
//!
//! API for Monitoring Event.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-monitoring-event/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "monitoring-event")]
pub mod client;
#[cfg(feature = "monitoring-event")]
pub mod ops;
#[cfg(all(feature = "monitoring-event", feature = "server"))]
pub mod server;
