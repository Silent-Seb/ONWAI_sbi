//! Nnwdaf_EventsSubscription (API version 1.5.0-alpha.2)
//!
//! Generated from `TS29520_Nnwdaf_EventsSubscription.yaml`.
//!
//! Specification: 3GPP TS 29.520 V20.1.0; 5G System; Network Data Analytics Services.
//!
//! Nnwdaf_EventsSubscription Service API.
//! © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
//! All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/nnwdaf-eventssubscription/v1";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "nnwdaf-eventssubscription";

#[cfg(feature = "nnwdaf-events-subscription")]
pub mod client;
#[cfg(feature = "nnwdaf-events-subscription")]
pub mod ops;
#[cfg(all(feature = "nnwdaf-events-subscription", feature = "server"))]
pub mod server;
