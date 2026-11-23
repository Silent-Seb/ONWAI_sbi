//! TS 28.532 Performance Threshold Monitoring MnS (API version 18.1.0)
//!
//! Generated from `TS28532_PerfMnS.yaml`.
//!
//! Specification: 3GPP TS 28.532; Generic management services
//!
//! OAS 3.0.1 definition of the Performance Threshold Monitoring MnS © 2023, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "perf-mn-s")]
pub mod client;
#[cfg(feature = "perf-mn-s")]
pub mod ops;
#[cfg(all(feature = "perf-mn-s", feature = "server"))]
pub mod server;
