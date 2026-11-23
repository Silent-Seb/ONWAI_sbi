//! Niwmsc_SMService (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29579_Niwmsc_SMService.yaml`.
//!
//! Specification: 3GPP TS 29.579 V20.0.0; 5G System; Interworking MSC For Short Message Services; Stage 3.
//!
//! SMS-IWMSC Short Message Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/niwmsc-smservice/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "niwmsc-smservice";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
