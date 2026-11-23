//! Namf_MBSCommunication (API version 1.2.0)
//!
//! Generated from `TS29518_Namf_MBSCommunication.yaml`.
//!
//! Specification: 3GPP TS 29.518 V19.5.0; 5G System; Access and Mobility Management Services
//!
//! AMF Communication Service for MBS.
//! © 2025, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/namf-mbs-comm/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "namf-mbs-comm";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
