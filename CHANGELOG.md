# Changelog

Nothing has been released or published yet. This records what the library holds and the behaviour fixed on the way, as a user of it
would notice it. The commit history has the detail.

## Unreleased (0.0.1)

Generated from the 3GPP OpenAPI files of Release 20 at `a781a631`.

### Added

- `sbi-core`, the hand-written runtime: `Nullable<T>`, extensible enumerations, `multipart/related`, URI and query building, the
  client transport over `reqwest` (HTTP/2, h2c), axum helpers, problem details and the `3gpp-Sbi-*` header names.
- A generator (`cargo xtask gen | check`) and the crates it writes, `sbi-base`, `sbi-ext` and `sbi-mgmt`: serde types, a typed client
  and a provider trait with an axum router per service, and notifiers and receiver traits for the callbacks.
- The `onwai-sbi` facade crate.
- A provider-side OAuth2 hook (`router_with`, `ScopeAuthorizer`) and a client-side `TokenProvider`.
- Typed `application/x-www-form-urlencoded` request bodies, and gzip request and response bodies.
- Request and response size limits (16 MiB) and default client timeouts.
- Verification: golden snapshots of the generator, a round trip of every schema (`cargo xtask verify-roundtrip`) and hostile requests
  against every operation and callback.
- Runnable examples: `nrf_register` and `nf_status_notification`.

### Fixed

- Types: integer widths follow the declared range; `allOf` members that redeclare a property are merged; unions try the more specific
  member first; `format: binary` in JSON is a `String`; `TRUE`/`FALSE` enumerations; removable (`nullable`) properties can be removed
  by a merge patch.
- Requests: array parameters are comma separated lists where the specification says so; path parameters the specification does not
  declare are still bound; base paths of the UDR data services and of the TS 28 services; callbacks with a fixed path are sent and
  served there; each operation asks for its own OAuth2 scope.
- Routers: errors are `application/problem+json`, unrouted paths and wrong methods included; services that share a base path can be
  merged; trailing slashes are kept.
- `Debug` output no longer prints tokens, keys, message bodies, query values or credential headers.

### Known limits

- `date-time`, `byte`, `uri` and similar formats are `String`; value constraints (ranges, patterns, lengths) are not checked.
- Some `oneOf` members with identical shapes cannot be told apart, and 21 schemas are listed as known round-trip failures
  (`codegen/roundtrip-known.txt`).
- Validating OAuth2 tokens is the application's job.
