//! Neasdf_DNSContext (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29556_Neasdf_DNSContext.yaml`.
//!
//! Specification: 3GPP TS 29.556 V20.0.0; 5G System; Edge Application Server Discovery Services; Stage3
//!
//! EASDF DNS Context Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/neasdf-dnscontext/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "neasdf-dnscontext";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
