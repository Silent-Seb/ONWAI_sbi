//! 3gpp-bdt (API version 1.4.0)
//!
//! Generated from `TS29122_ResourceManagementOfBdt.yaml`.
//!
//! Specification: 3GPP TS 29.122 V19.5.0 T8 reference point for Northbound APIs
//!
//! API for BDT resouce management.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-bdt/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "resource-management-of-bdt")]
pub mod client;
#[cfg(feature = "resource-management-of-bdt")]
pub mod ops;
#[cfg(all(feature = "resource-management-of-bdt", feature = "server"))]
pub mod server;
