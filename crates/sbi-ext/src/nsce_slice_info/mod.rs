//! NSCE_SliceInfo (API version 1.1.0)
//!
//! Generated from `TS24549_NSCE_SliceInfo.yaml`.
//!
//! Specification: 3GPP TS 24.549 V19.1.0 Network slice capability enablement- Service Enabler; Architecture Layer for Verticals (SEAL); Protocol specification; Stage 3.
//!
//! API for notification of slice information.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsce_sliceinfo/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
