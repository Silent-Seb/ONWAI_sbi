//! Nspaf_SecuredPacket (API version 1.4.0-alpha.1)
//!
//! Generated from `TS29544_Nspaf_SecuredPacket.yaml`.
//!
//! Specification: 3GPP TS 29.544, SP-AF Services, version V20.0.0
//!
//! Nspaf Secured Packet Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nspaf-secured-packet/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nspaf-secured-packet";

#[cfg(feature = "nspaf-secured-packet")]
pub mod client;
#[cfg(feature = "nspaf-secured-packet")]
pub mod ops;
#[cfg(all(feature = "nspaf-secured-packet", feature = "server"))]
pub mod server;
