//! GMDviaMBMSbyMB2 (API version 1.4.0)
//!
//! Generated from `TS29122_GMDviaMBMSbyMB2.yaml`.
//!
//! Specification: 3GPP TS 29.122 V19.5.0 T8 reference point for Northbound APIs
//!
//! API for Group Message Delivery via MBMS by MB2
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-group-message-delivery-mb2/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
