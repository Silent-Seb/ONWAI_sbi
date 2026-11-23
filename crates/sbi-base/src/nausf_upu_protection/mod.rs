//! Nausf_UPUProtection Service (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29509_Nausf_UPUProtection.yaml`.
//!
//! Specification: 3GPP TS 29.509 V20.0.0; 5G System; Authentication Server Services
//!
//! AUSF UPU Protection Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nausf-upuprotection/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nausf-upuprotection";

#[cfg(feature = "nausf-upu-protection")]
pub mod client;
#[cfg(feature = "nausf-upu-protection")]
pub mod ops;
#[cfg(all(feature = "nausf-upu-protection", feature = "server"))]
pub mod server;
