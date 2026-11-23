//! JOSE Protected Message Forwarding API (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29573_JOSEProtectedMessageForwarding.yaml`.
//!
//! Specification: 3GPP TS 29.573 V20.0.0; 5G System; Public Land Mobile Network (PLMN) Interconnection; Stage 3
//!
//! N32-f Message Forwarding Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/n32f-forward/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
