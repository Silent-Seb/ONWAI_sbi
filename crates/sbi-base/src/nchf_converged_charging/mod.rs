//! Nchf_ConvergedCharging (API version 3.4.0-alpha.2)
//!
//! Generated from `TS32291_Nchf_ConvergedCharging.yaml`.
//!
//! Specification: 3GPP TS 32.291 V20.1.0: Telecommunication management; Charging management; 5G system, charging service; Stage 3.
//!
//! ConvergedCharging Service    © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nchf-convergedcharging/v3";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nchf-convergedcharging";

#[cfg(feature = "nchf-converged-charging")]
pub mod client;
#[cfg(feature = "nchf-converged-charging")]
pub mod ops;
#[cfg(all(feature = "nchf-converged-charging", feature = "server"))]
pub mod server;
