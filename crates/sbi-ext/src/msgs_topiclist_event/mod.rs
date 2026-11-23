//! MSGS_TopiclistEvent (API version 1.2.0-alpha.1)
//!
//! Generated from `TS29538_MSGS_TopiclistEvent.yaml`.
//!
//! Specification: 3GPP TS 29.538 V20.0.0; Enabling MSGin5G Service; Application Programming Interfaces (API) specification; Stage 3
//!
//! API for Topic Messaging Event Service.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/msgs-topiclistevent/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "msgs-topiclistevent";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
