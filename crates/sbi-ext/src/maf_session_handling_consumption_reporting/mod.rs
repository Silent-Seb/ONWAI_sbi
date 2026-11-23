//! Maf_SessionHandling_ConsumptionReporting (API version 1.0.1)
//!
//! Generated from `TS26510_Maf_SessionHandling_ConsumptionReporting.yaml`.
//!
//! Specification: TS 26.510 V18.4.0; Media Delivery; Interactions and APIs for media session handling
//!
//! Media Delivery: Consumption Reporting API
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-maf-session-handling/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "consumption-report_submit";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
