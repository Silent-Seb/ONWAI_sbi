//! NSCE Server Network Slice Requirements Verification and Alignment Service (API version 1.0.0)
//!
//! Generated from `TS29435_NSCE_SliceReqVerifyAndAlign.yaml`.
//!
//! Specification: 3GPP TS 29.435 V18.1.0; Service Enabler Architecture Layer for Verticals (SEAL); Network Slice Capability Enablement (NSCE) Server Service(s); Stage 3.
//!
//! NSCE Server Network Slice Requirements Verification and Alignment Service.
//! © 2024, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsce-srva/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
