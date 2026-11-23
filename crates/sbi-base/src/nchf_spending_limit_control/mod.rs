//! Nchf_SpendingLimitControl (API version 1.4.0)
//!
//! Generated from `TS29594_Nchf_SpendingLimitControl.yaml`.
//!
//! Specification: 3GPP TS 29.594 V19.3.0; 5G System; Spending Limit Control Service.
//!
//! Nchf Spending Limit Control Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nchf-spendinglimitcontrol/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nchf-spendinglimitcontrol";

#[cfg(feature = "nchf-spending-limit-control")]
pub mod client;
#[cfg(feature = "nchf-spending-limit-control")]
pub mod ops;
#[cfg(all(feature = "nchf-spending-limit-control", feature = "server"))]
pub mod server;
