//! TS 28.550 Performance Measurement Job Control Service (API version 19.0.0)
//!
//! Generated from `TS28550_PerfMeasJobCtrlMnS.yaml`.
//!
//! Specification: 3GPP TS 28.550 Performance assurance
//!
//! OAS 3.0.1 specification of the Performance Measurement Job Control Service @ 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/PerfMeasJobCtrlMnS/{MnSVersion}";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
