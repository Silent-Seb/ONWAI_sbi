//! MBS User Service Announcement (API version 2.2.3)
//!
//! Generated from `TS26517_MBSUserServiceAnnouncement.yaml`.
//!
//! Specification: 3GPP TS 26.517 V19.3.0; 5G Multicast-Broadcast User Services; Protocols and Formats
//!
//! MBS User Service Announcement Element units.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
