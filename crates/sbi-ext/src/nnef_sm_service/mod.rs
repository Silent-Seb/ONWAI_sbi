//! Nnef_SMService (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29541_Nnef_SMService.yaml`.
//!
//! Specification: 3GPP TS 29.541 V20.0.0; 5G System; Session Management Services for Non-IP Data Delivery (NIDD) and Short Message Services (SMS); Stage 3.
//!
//! Nnef SMService Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-smservice/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-smservice";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
