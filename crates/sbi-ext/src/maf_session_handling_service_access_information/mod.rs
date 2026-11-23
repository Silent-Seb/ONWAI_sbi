//! Maf_SessionHandling_ServiceAccessInformation (API version 1.1.1)
//!
//! Generated from `TS26510_Maf_SessionHandling_ServiceAccessInformation.yaml`.
//!
//! Specification: TS 26.510 V19.2.0; Media Delivery; Interactions and APIs for media session handling
//!
//! Media Delivery: Service Access Information API
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-maf-session-handling/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "service-access-information_retrieve";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
