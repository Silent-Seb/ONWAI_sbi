//! Mbar_Management_Sessions (API version 1.0.0)
//!
//! Generated from `TS26264_Mbar_Management_Sessions.yaml`.
//!
//! Specification: TS 26.264 v19.0.0; IMS-based AR Real-Time Communication
//!
//! Base Avatar Repository Management API - Sessions
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-mbar-management/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "session_create";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
