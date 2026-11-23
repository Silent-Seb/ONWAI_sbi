//! Hand-written runtime shared by every generated 3GPP SBI crate.
//!
//! Planned contents (see the repository README, Phase 2): `Nullable<T>` for the 3GPP `…Rm`
//! attributes, `ExtEnum<E>` for extensible enums, `ProblemDetails`, `multipart/related`,
//! JSON-Patch, OAuth2 token provider, `3gpp-Sbi-*` headers, and the client/server transports.

/// 3GPP release the generated code is derived from.
pub const SPEC_RELEASE: &str = "Rel-20";

/// Upstream repository that publishes the OpenAPI source files.
pub const SPEC_REPOSITORY: &str = "https://forge.3gpp.org/rep/all/5G_APIs";

/// Commit of [`SPEC_REPOSITORY`] the generated code was produced from.
pub const SPEC_COMMIT: &str = "a781a631e6f0096224040e08b1dd2fd4bdd071b5";
