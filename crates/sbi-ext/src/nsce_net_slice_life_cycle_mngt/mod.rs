//! NSCE Server Network Slice LifeCycle Management (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29435_NSCE_NetSliceLifeCycleMngt.yaml`.
//!
//! Specification: 3GPP TS 29.435 V20.0.0; Service Enabler Architecture Layer for Verticals (SEAL); Network Slice Capability Exposure (NSCE) Server Service(s); Stage 3.
//!
//! NSCE Server Network Slice LifeCycle Management.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsce-nslcm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
