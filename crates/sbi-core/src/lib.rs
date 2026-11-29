//! Hand-written runtime shared by every generated 3GPP SBI crate.
//!
//! | Module | Purpose |
//! |---|---|
//! | [`nullable`] | `Nullable<T>` — 3GPP "removable attribute" (`…Rm`): absent / `null` / value |
//! | [`ext_enum`] | `ExtEnum<E>` — extensible enums that tolerate values from later releases |
//! | [`multipart_related`] | `multipart/related` codec for JSON + binary (N1/N2/SMS) payloads |
//! | [`encoding`] | `Content-Encoding: gzip` of request and response bodies |
//! | [`form`] | `application/x-www-form-urlencoded` bodies (access token requests) |
//! | [`headers`] | media types and the `3gpp-Sbi-*` custom header names |
//! | [`uri`] | `apiRoot` + base path + path templates, query-string building |
//! | [`client`] | `Request`/`Response`, `Transport` seam, `SbiClient`, `ReqwestTransport` (feature `reqwest`) |
//! | [`auth`] | `TokenProvider` seam for OAuth2 client-credentials |
//! | [`redact`] | `Redacted`: how generated types print key material and tokens in `Debug` |
//! | [`problem`] | minimal `application/problem+json` body for framework-generated errors |
//! | [`serve`] | provider side, framework-agnostic: `Incoming` request parsing, reply builders |
//! | `server` | axum glue for generated routers (feature `axum`) |

pub mod auth;
pub mod client;
pub mod encoding;
pub mod error;
pub mod ext_enum;
pub mod form;
pub mod headers;
pub mod multipart_related;
pub mod nullable;
pub mod problem;
pub mod redact;
pub mod serve;
#[cfg(feature = "axum")]
pub mod server;
pub mod union_support;
pub mod uri;

/// Re-exported so generated code can name `http::Method` without depending on `http` itself.
pub use http;

pub use error::{Error, Result};
pub use ext_enum::ExtEnum;
pub use nullable::Nullable;

/// 3GPP release the generated code is derived from.
pub const SPEC_RELEASE: &str = "Rel-20";

/// Upstream repository that publishes the OpenAPI source files.
pub const SPEC_REPOSITORY: &str = "https://forge.3gpp.org/rep/all/5G_APIs";

/// Commit of [`SPEC_REPOSITORY`] the generated code was produced from.
pub const SPEC_COMMIT: &str = "a781a631e6f0096224040e08b1dd2fd4bdd071b5";
