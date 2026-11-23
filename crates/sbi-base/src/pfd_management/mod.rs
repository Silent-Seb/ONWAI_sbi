//! 3gpp-pfd-management (API version 1.4.0)
//!
//! Generated from `TS29122_PfdManagement.yaml`.
//!
//! Specification: 3GPP TS 29.122 V19.5.0 T8 reference point for Northbound APIs
//!
//! API for PFD management.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-pfd-management/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "pfd-management")]
pub mod client;
#[cfg(feature = "pfd-management")]
pub mod ops;
#[cfg(all(feature = "pfd-management", feature = "server"))]
pub mod server;
