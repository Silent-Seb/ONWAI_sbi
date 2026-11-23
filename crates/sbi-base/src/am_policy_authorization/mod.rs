//! 3gpp-am-policyauthorization (API version 1.3.0-alpha.1)
//!
//! Generated from `TS29522_AMPolicyAuthorization.yaml`.
//!
//! Specification: 3GPP TS 29.522 V20.0.0; 5G System; Network Exposure Function Northbound APIs.
//!
//! API for AM policy authorization.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/3gpp-am-policyauthorization/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

#[cfg(feature = "am-policy-authorization")]
pub mod client;
#[cfg(feature = "am-policy-authorization")]
pub mod ops;
#[cfg(all(feature = "am-policy-authorization", feature = "server"))]
pub mod server;
