//! Nhss_imsEE (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29562_Nhss_imsEE.yaml`.
//!
//! Specification: 3GPP TS 29.562 V20.1.0; Home Subscriber Server (HSS) Services
//!
//! Nhss Event Exposure Service for IMS.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-ims-ee/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-ims-ee";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
