//! Nnwdaf_VFLInference (API version 1.1.0-alpha.2)
//!
//! Generated from `TS29520_Nnwdaf_VFLInference.yaml`.
//!
//! Specification: 3GPP TS 29.520 V20.1.0; 5G System; Network Data Analytics Services.
//!
//! Nnwdaf_VFLInference API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnwdaf-vflinference/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnwdaf-vflinference";

#[cfg(feature = "nnwdaf-vfl-inference")]
pub mod client;
#[cfg(feature = "nnwdaf-vfl-inference")]
pub mod ops;
#[cfg(all(feature = "nnwdaf-vfl-inference", feature = "server"))]
pub mod server;
