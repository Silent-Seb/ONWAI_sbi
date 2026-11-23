//! Nnef_PFDmanagement Service API (API version 1.5.0-alpha.1)
//!
//! Generated from `TS29551_Nnef_PFDmanagement.yaml`.
//!
//! Specification: 3GPP TS 29.551 v20.0.0, 5G System; Packet Flow Description Management Service
//!
//! Packet Flow Description Management Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnef-pfdmanagement/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnef-pfdmanagement";

#[cfg(feature = "nnef-pf-dmanagement")]
pub mod client;
#[cfg(feature = "nnef-pf-dmanagement")]
pub mod ops;
#[cfg(all(feature = "nnef-pf-dmanagement", feature = "server"))]
pub mod server;
