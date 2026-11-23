//! Nausf_SoRProtection Service (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29509_Nausf_SoRProtection.yaml`.
//!
//! Specification: 3GPP TS 29.509 V20.0.0; 5G System; Authentication Server Services
//!
//! AUSF SoR Protection Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nausf-sorprotection/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nausf-sorprotection";

#[cfg(feature = "nausf-so-r-protection")]
pub mod client;
#[cfg(feature = "nausf-so-r-protection")]
pub mod ops;
#[cfg(all(feature = "nausf-so-r-protection", feature = "server"))]
pub mod server;
