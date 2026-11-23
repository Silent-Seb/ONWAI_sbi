//! 3gpp-msisdn-less-mo-sms (API version 1.2.0)
//!
//! Generated from `TS29122_MsisdnLessMoSms.yaml`.
//!
//! Specification: 3GPP TS 29.122 V17.6.0 T8 reference point for Northbound APIs
//!
//! API for MSISDN-less Mobile Originated SMS.
//! © 2022, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC).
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
