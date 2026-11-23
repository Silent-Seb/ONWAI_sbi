//! 3gpp-device-triggering (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29122_DeviceTriggering.yaml`.
//!
//! Specification: 3GPP TS 29.122 V20.0.0 T8 reference point for Northbound APIs
//!
//! API for device trigger.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-device-triggering/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
