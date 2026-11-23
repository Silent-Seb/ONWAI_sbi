//! MSGS_MSGDelivery (API version 1.2.0)
//!
//! Generated from `TS29538_MSGS_MSGDelivery.yaml`.
//!
//! Specification: 3GPP TS 29.538 V19.4.0; Enabling MSGin5G Service; Application Programming Interfaces (API) specification; Stage 3
//!
//! API for MSGG MSGin5G Server Message Delivery Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/msgs-msgdelivery/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
