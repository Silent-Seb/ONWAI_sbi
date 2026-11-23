//! Ntsctsf_TimeSynchronization Service API (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29565_Ntsctsf_TimeSynchronization.yaml`.
//!
//! Specification: 3GPP TS 29.565 V20.0.0; 5G System; Time Sensitive Communication and Time Synchronization Function Services; Stage 3.
//!
//! TSCTSF Time Synchronization Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ntsctsf-time-sync/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ntsctsf-time-sync";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
