//! Nlmf_DataExposure (API version 1.1.0-alpha.1)
//!
//! Generated from `TS29572_Nlmf_DataExposure.yaml`.
//!
//! Specification: 3GPP TS 29.572 V20.0.0; 5G System; Location Management Services; Stage 3
//!
//! LMF Data Exposure Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nlmf-dataexposure/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nlmf-dataexposure";

#[cfg(feature = "nlmf-data-exposure")]
pub mod client;
#[cfg(feature = "nlmf-data-exposure")]
pub mod ops;
#[cfg(all(feature = "nlmf-data-exposure", feature = "server"))]
pub mod server;
