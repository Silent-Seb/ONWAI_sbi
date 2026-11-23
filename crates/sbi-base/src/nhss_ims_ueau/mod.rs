//! Nhss_imsUEAU (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29562_Nhss_imsUEAU.yaml`.
//!
//! Specification: 3GPP TS 29.562 Home Subscriber Server (HSS) Services, version 20.0.0
//!
//! Nhss UE Authentication Service for IMS.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nhss-ims-ueau/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nhss-ims-ueau";

#[cfg(feature = "nhss-ims-ueau")]
pub mod client;
#[cfg(feature = "nhss-ims-ueau")]
pub mod ops;
#[cfg(all(feature = "nhss-ims-ueau", feature = "server"))]
pub mod server;
