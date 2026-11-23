//! Maf_Provisioning_EventDataProcessing (API version 1.0.1)
//!
//! Generated from `TS26510_Maf_Provisioning_EventDataProcessing.yaml`.
//!
//! Specification: TS 26.510 V18.4.0; Media Delivery; Interactions and APIs for media session handling
//!
//! Media Delivery: Event Data Processing Provisioning API
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-maf-provisioning/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "event-data-processing-configuration_create";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
