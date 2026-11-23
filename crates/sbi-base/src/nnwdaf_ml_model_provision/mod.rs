//! Nnwdaf_MLModelProvision (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29520_Nnwdaf_MLModelProvision.yaml`.
//!
//! Specification: 3GPP TS 29.520 V20.1.0; 5G System; Network Data Analytics Services.
//!
//! Nnwdaf_MLModelProvision API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnwdaf-mlmodelprovision/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnwdaf-mlmodelprovision";

#[cfg(feature = "nnwdaf-ml-model-provision")]
pub mod client;
#[cfg(feature = "nnwdaf-ml-model-provision")]
pub mod ops;
#[cfg(all(feature = "nnwdaf-ml-model-provision", feature = "server"))]
pub mod server;
