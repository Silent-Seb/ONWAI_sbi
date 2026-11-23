//! N32 Handshake API (API version 1.4.1)
//!
//! Generated from `TS29573_N32_Handshake.yaml`.
//!
//! Specification: 3GPP TS 29.573 V19.7.0; 5G System; Public Land Mobile Network (PLMN) Interconnection; Stage 3
//!
//! N32-c Handshake Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/n32c-handshake/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "n32-handshake")]
pub mod client;
#[cfg(feature = "n32-handshake")]
pub mod ops;
#[cfg(all(feature = "n32-handshake", feature = "server"))]
pub mod server;
