//! MSGG_N3GDelivery (API version 1.2.0)
//!
//! Generated from `TS29538_MSGG_N3GDelivery.yaml`.
//!
//! Specification: 3GPP TS 29.538 V19.4.0; Enabling MSGin5G Service; Application Programming Interfaces (API) specification; Stage 3
//!
//! API for MSGG N3G Message Delivery Service.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/msgg-n3gdelivery/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
