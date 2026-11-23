//! Eees_ACREvents (API version 1.2.0)
//!
//! Generated from `TS24558_Eees_ACREvents.yaml`.
//!
//! Specification: 3GPP TS 24.558 V19.5.0 Enabling Edge Applications; Protocol specification.
//!
//! API for ACR events subscription and notification.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/eees-acrevents/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
