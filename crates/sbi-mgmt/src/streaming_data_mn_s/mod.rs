//! TS 28.532 Streaming data reporting service (API version 19.1.0)
//!
//! Generated from `TS28532_StreamingDataMnS.yaml`.
//!
//! OAS 3.0.1 specification for the Streaming data reporting service (Streaming MnS) © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/StreamingDataReportingMnS/{MnSVersion}";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
