//! Nhss_imsUECM (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29562_Nhss_imsUECM.yaml`.
//!
//! Specification: 3GPP TS 29.562 Home Subscriber Server (HSS) Services, version 20.0.0
//!
//! Nhss UE Context Management Service for IMS.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-ims-uecm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-ims-uecm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
