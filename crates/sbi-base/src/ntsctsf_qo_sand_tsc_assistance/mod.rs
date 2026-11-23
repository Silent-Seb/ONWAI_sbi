//! Ntsctsf_QoSandTSCAssistance Service API (API version 1.3.0-alpha.2)
//!
//! Generated from `TS29565_Ntsctsf_QoSandTSCAssistance.yaml`.
//!
//! Specification: 3GPP TS 29.565 V20.1.0; 5G System; Time Sensitive Communication and Time Synchronization function Services; Stage 3.
//!
//! TSCTSF QoS and TSC Assistance Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/ntsctsf-qos-tscai/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "ntsctsf-qos-tscai";

#[cfg(feature = "ntsctsf-qo-sand-tsc-assistance")]
pub mod client;
#[cfg(feature = "ntsctsf-qo-sand-tsc-assistance")]
pub mod ops;
#[cfg(all(feature = "ntsctsf-qo-sand-tsc-assistance", feature = "server"))]
pub mod server;
