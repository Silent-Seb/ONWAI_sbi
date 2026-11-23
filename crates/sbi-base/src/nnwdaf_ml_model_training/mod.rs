//! Nnwdaf_MLModelTraining (API version 1.2.0-alpha.2)
//!
//! Generated from `TS29520_Nnwdaf_MLModelTraining.yaml`.
//!
//! Specification: 3GPP TS 29.520 V20.1.0; 5G System; Network Data Analytics Services.
//!
//! Nnwdaf_MLModelTraining API Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnwdaf-mlmodeltraining/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnwdaf-mlmodeltraining";

#[cfg(feature = "nnwdaf-ml-model-training")]
pub mod client;
#[cfg(feature = "nnwdaf-ml-model-training")]
pub mod ops;
#[cfg(all(feature = "nnwdaf-ml-model-training", feature = "server"))]
pub mod server;
