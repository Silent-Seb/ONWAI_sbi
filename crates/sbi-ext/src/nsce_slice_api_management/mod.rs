//! NSCE_Server Slice API Management Service (API version 1.1.0)
//!
//! Generated from `TS29435_NSCE_SliceApiManagement.yaml`.
//!
//! Specification: 3GPP TS 29.435 V19.3.0; Service Enabler Architecture Layer for Verticals (SEAL); Network Slice Capability Exposure (NSCE) Server Services; Stage 3.
//!
//! NSCE Server Slice API Management Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nsce-sam/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
