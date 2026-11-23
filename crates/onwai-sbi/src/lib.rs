//! # onwai-sbi
//!
//! Rust types, clients, servers and callbacks for the **3GPP 5G Service Based Interfaces**, generated from the
//! official OpenAPI files published at <https://forge.3gpp.org/rep/all/5G_APIs> (Rel-20).
//!
//! This crate only re-exports the pieces:
//!
//! | Re-export | Crate | Contents |
//! |---|---|---|
//! | [`runtime`] | `sbi-core` | transport, `Nullable`/`ExtEnum`, multipart/related, request parsing, axum glue |
//! | [`base`] | `sbi-base` | the 122 mutually-referencing spec files: `Namf_*`, `Nsmf_*`, `Nudm_*`, `Npcf_*`, `Nnrf_*`, `Nausf_*`, `Nchf_*`, TS 28 NRMs, common data, … |
//! | `ext` (feature `ext`) | `sbi-ext` | the other 367 APIs |
//! | `mgmt` (feature `mgmt`) | `sbi-mgmt` | TS 28 management (MnS) APIs |
//!
//! Each API is a module (`base::nnrf_nf_management`, …) with `types`, `ops`, `client` and `server` submodules;
//! its client/server code sits behind a Cargo feature named like the module in kebab-case — enable it on the
//! underlying crate (e.g. `sbi-base/nnrf-nf-management`).
//!
//! © 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC); see `NOTICE.md`.

pub use sbi_base as base;
pub use sbi_core as runtime;
#[cfg(feature = "ext")]
pub use sbi_ext as ext;
#[cfg(feature = "mgmt")]
pub use sbi_mgmt as mgmt;
