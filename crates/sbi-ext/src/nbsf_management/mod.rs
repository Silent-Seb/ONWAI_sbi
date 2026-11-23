//! Nbsf_Management (API version 1.6.0-alpha.2)
//!
//! Generated from `TS29521_Nbsf_Management.yaml`.
//!
//! Specification: 3GPP TS 29.521 V20.1.0; 5G System; Binding Support Management Service.
//!
//! Binding Support Management Service API.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nbsf-management/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nbsf-management";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
