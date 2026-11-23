//! Nchf_OfflineOnlyCharging (API version 1.2.0)
//!
//! Generated from `TS32291_Nchf_OfflineOnlyCharging.yaml`.
//!
//! Specification: 3GPP TS 32.291 V18.7.0: Telecommunication management; Charging management; 5G system, charging service; Stage 3.
//!
//! OfflineOnlyCharging Service
//! © 2022, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nchf-offlineonlycharging/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nchf-offlineonlycharging";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
