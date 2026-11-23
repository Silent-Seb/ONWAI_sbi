//! Mbar_Management_Avatars (API version 1.0.0)
//!
//! Generated from `TS26264_Mbar_Management_Avatars.yaml`.
//!
//! Specification: TS 26.264 V19.1.0; IMS-based AR Real-Time Communication
//!
//! Base Avatar Repository Management API - Avatars
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-mbar-management/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "avatar_create";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
