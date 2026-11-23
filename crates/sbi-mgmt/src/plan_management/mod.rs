//! 3GPP Plan Provisioning Management API (API version 19.2.0)
//!
//! Generated from `TS28572_PlanManagement.yaml`.
//!
//! Specification: 3GPP TS 28.572; Generic management services
//!
//! OAS 3.0.1 specification of API for managing network configuration plans and related jobs © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

pub mod types;

/// Path prefix of the service after `apiRoot`.
pub const BASE_PATH: &str = "/plan-management/{MnSVersion}";
/// OAuth2 scope requested for this service (empty when the spec names none).
pub const SCOPE: &str = "";

pub mod client;
pub mod ops;
#[cfg(feature = "server")]
pub mod server;
