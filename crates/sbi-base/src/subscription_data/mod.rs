//! Unified Data Repository Service API file for subscription data (API version -)
//!
//! Generated from `TS29505_Subscription_Data.yaml`.
//!
//! Specification: 3GPP TS 29.505 V20.0.0; 5G System; Usage of the Unified Data Repository Service for subscription data; Stage 3
//!
//! Unified Data Repository Service (subscription data).
//! The API version is defined in 3GPP TS 29.504.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nudr-dr/v2";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nudr-dr";

#[cfg(feature = "subscription-data")]
pub mod client;
#[cfg(feature = "subscription-data")]
pub mod ops;
#[cfg(all(feature = "subscription-data", feature = "server"))]
pub mod server;
