# ONWAI_sbi

Rust types, clients and server traits for the **3GPP 5G Service Based Interfaces (SBI)** — the HTTP/JSON
APIs that network functions (NFs) in the 5G Core use to talk to each other (AMF, SMF, UDM, PCF, NRF,
AUSF, UDR, NSSF, CHF, NWDAF, NEF, …).

The library is **generated from the official 3GPP OpenAPI specifications**, not transcribed by hand, so it
can follow each 3GPP release by re-running the generator.

> **Status: pre-alpha.** Done so far (Phase 0–3): workspace and pinned spec submodule; the spec analysis tooling
> (`cargo xtask stats | crates`); the hand-written **`sbi-core` runtime**; and the **type generator**: all 7,356
> schemas of the 495 spec files are generated as serde types into `sbi-base` / `sbi-ext` / `sbi-mgmt`
> (9,288 Rust items including synthesised inline types), every item compile-checked, with runtime semantics tests.
> Also generated: a **typed async client per service** (441 clients, 2,283 operations), compile-checked and
> exercised end-to-end against a mock NRF. Not done yet: server traits, the axum adapter and callbacks. Sections marked *(planned)* describe the target state.

---

## Source of the API definitions

All interface definitions come from the 3GPP OpenAPI repository:

> **<https://forge.3gpp.org/rep/all/5G_APIs>**
> *OpenAPI Specification Files for 3GPP 5G Core Network (Release 20)*

| | |
|---|---|
| Upstream repository | <https://forge.3gpp.org/rep/all/5G_APIs> (`https://forge.3gpp.org/rep/all/5G_APIs.git`) |
| Release / branch | Rel-20 (`REL-20`, status "Open"), API version "September 2026" |
| Pinned commit | `a781a631e6f0096224040e08b1dd2fd4bdd071b5` (2026-10-03) |
| Scope | **495 OpenAPI 3.0.x YAML files** (~10.9 MB, 7,356 schemas, 2,214 operations, 57,462 `$ref`s) |
| Normative text | Each file's `externalDocs` points at the defining 3GPP TS (e.g. TS 29.518 for `Namf_*`) |

The YAML files are consumed as a **read-only git submodule** at `specs/5G_APIs` *(planned)*. They are the
single source of truth, and nothing in the generated code is edited by hand.

© 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved. The 3GPP
copyright notice and the provenance of the specs are kept in [`NOTICE.md`](NOTICE.md) *(planned)*. The
OpenAPI files are 3GPP's work and the Rust code derived from them stays attributed to them. Where this
README and a 3GPP specification disagree, **the specification wins**.

---

## What it is

A library for implementing or consuming SBI services in a 5G Core network function:

- **Data types**: every `components/schemas` entry becomes a `serde`-serialisable Rust struct or enum,
  with 3GPP idioms handled for you (extensible enums, removable/nullable `…Rm` attributes, `oneOf` unions,
  JSON-Patch bodies).
- **Clients**: one typed async client per service (for example `Namf_Communication`), with one method
  per `operationId`.
- **Server traits**: one framework-agnostic `async` trait per service that you implement to *provide* the
  service, plus an optional [axum](https://github.com/tokio-rs/axum) adapter.
- **Callbacks/notifications**: handler traits for receiving notifications, and helpers for sending them
  to the callback URI carried in a request body.
- **Runtime support** (`sbi-core`, hand-written, implemented): see the table below.

### `sbi-core` runtime (implemented)

| Module | What it provides |
|---|---|
| `nullable` | `Nullable<T>` for the 3GPP removable-attribute (`…Rm`) pattern: absent / `null` / value, via `#[serde(with = "sbi_core::nullable::field")]` |
| `ext_enum` | `ExtEnum<E>`: extensible enums that accept values defined in later releases |
| `multipart_related` | `multipart/related` encode/decode (JSON root part + binary parts by `Content-Id`) |
| `headers` | media-type constants and the 39 `3gpp-Sbi-*` / `3gpp-Connect-*` header names from the spec's ABNF files |
| `uri` | `apiRoot` + base path joining, path-template expansion with encoding, query builder (form/explode/CSV/JSON) |
| `client` | `Request`/`Response`, `Transport` trait, `SbiClient` (bearer token injection), `ReqwestTransport` (feature `reqwest`; rustls, HTTP/2, h2c, redirects *not* followed) |
| `auth` | `TokenProvider` trait with `NoAuth` / `StaticToken` (the NRF client-credentials exchange needs generated types and will live above `sbi-core`) |
| `problem` | `GenericProblem`: wire-compatible *subset* of `ProblemDetails` for errors raised by the framework itself. The full TS 29.571 `ProblemDetails` is generated and used in operation response enums |
| `server` | axum helpers (feature `axum`): problem responses, JSON body decoding with 400/415 errors, `ScopeAuthorizer` hook |

Not in scope: NF business logic, the PFCP/N2/NAS/GTP-U protocols (non-HTTP), and the non-YAML assets
in the 3GPP repo (`.xsd`, `.xml`, `.json`). The `TS29500_CustomHeaders.abnf` headers are implemented by
hand in `sbi-core`.

---

## Repository layout *(planned)*

```
ONWAI_sbi/
├── README.md
├── LICENSE                      # Apache-2.0 (code)
├── NOTICE.md                    # 3GPP copyright + spec provenance + pinned commit
├── Cargo.toml                   # workspace
├── rust-toolchain.toml
├── .gitmodules                  # specs/5G_APIs -> forge.3gpp.org/rep/all/5G_APIs (REL-20, pinned)
├── specs/
│   └── 5G_APIs/                 # git submodule: the 3GPP YAML source (read-only)
├── codegen/
│   └── crates.toml              # spec file -> crate/module/feature mapping and naming overrides
├── crates/
│   ├── sbi-core/                # hand-written runtime shared by all generated code
│   ├── sbi-codegen/             # the generator: load -> resolve $refs -> IR -> emit Rust
│   ├── xtask/                   # `cargo xtask gen | check | list | stats | bump-spec`
│   ├── sbi-base/                # GENERATED: the 122-file mutually-referencing "kernel" (see below)
│   ├── sbi-ext/                 # GENERATED: the other 367 files — NEF/CAPIF exposure, SA6 edge/SEAL/V2X/UAS, AI/ML, 5GMS, ...
│   ├── sbi-mgmt/                # GENERATED: 6 acyclic TS 28 management (MnS) files
│   └── onwai-sbi/               # facade crate: re-exports everything behind feature flags
├── examples/                    # NRF register/discover, AMF client, SMF server (axum), notifications
├── tests/                       # spec-coverage test and golden tests for the generator
├── fixtures/                    # tiny OpenAPI files, one per mapping rule
├── docs/                        # architecture, mapping rules, regenerating, adding a new release
└── .github/workflows/ci.yml
```

The split between crates is configured in `codegen/crates.toml`. The generator builds the cross-file
dependency graph and fails if the crate graph would not be acyclic.

**Why a `sbi-base` kernel crate.** 3GPP's "CommonData" files are not leaves: `TS29571_CommonData.yaml`
(referenced ~24,000 times) itself references types in `TS29572_Nlmf_Location`, `TS29514_Npcf_PolicyAuthorization`,
`TS29503_Nudm_SDM`, …, which reference it back. Measured on the pinned commit, **122 files form one strongly
connected component** (73 TS 29, 38 TS 28, 10 TS 26, 1 TS 32 — including `Namf_*`, `Nudm_*`, `Npcf_*`,
`Nnrf_*`, `Nsmf_*` and the TS 28 NRMs), plus eight small cycles of 2–5 files; the other 349 files are
acyclic. Rust crates cannot depend on each other cyclically (modules inside one crate can), so every
strongly connected group is generated into a single crate: `sbi-base` holds the kernel and nothing it
depends on is outside it; `sbi-ext` (367 files) and `sbi-mgmt` (6 files) sit on top of it. Splitting `sbi-ext`
further by topic (SEAL, AI/ML, edge, media, …) was tried and always produced crate dependency cycles, because
the topics reference each other, so `cargo xtask crates` validates the grouping instead. Because the kernel's data types reference each other, they are always compiled together;
**clients, servers and callbacks stay individually feature-gated per API.** Reproduce the numbers with
`cargo xtask stats`.

### Layout of a generated API module

Each YAML file becomes one module (`TS29518_Namf_Communication.yaml` → `namf_communication`).
If two files collapse to the same module name inside a crate (for example `CommonData`), the module name keeps
its spec prefix (`ts29571_common_data`).

```
sbi-base/src/namf_communication/
├── mod.rs         # SERVICE_NAME, API_VERSION, BASE_PATH ("/namf-comm/v1"), OAUTH_SCOPES, spec reference
├── types.rs       # components/schemas -> structs / enums
├── params.rs      # path / query / header parameters and per-operation response enums
├── client.rs      # NamfCommunicationClient<T: Transport>
├── server.rs      # trait NamfCommunicationService  (+ axum router, feature `server`)
└── callbacks.rs   # notification handler traits and "send to callback URI" helpers
```

---

## Usage *(planned API, subject to change)*

```toml
[dependencies]
onwai-sbi = { version = "0.1", features = ["nnrf-nfmanagement", "nnrf-nfdiscovery", "client"] }
```

Consume a service:

```rust
use onwai_sbi::base::nnrf_nfdiscovery::{NnrfNfDiscoveryClient, params::SearchNfInstancesParams};
use onwai_sbi::core::client::ReqwestTransport;

let nrf = NnrfNfDiscoveryClient::new(ReqwestTransport::new("https://nrf.example.com")?);
let found = nrf
    .search_nf_instances(SearchNfInstancesParams::new("AMF", "SMF"))
    .await?;
```

Provide a service:

```rust
use onwai_sbi::base::namf_communication::server::{NamfCommunicationService, router};

struct Amf;
impl NamfCommunicationService for Amf {
    // implement the operations you support; the rest return 501 / ProblemDetails by default
}

let app = router(Amf);                      // axum::Router
```

Operations return a per-operation response enum that mirrors the OpenAPI responses (`Ok200(T)`,
`NoContent204`, redirect `307`/`308` with `Location`, `Problem { status, ProblemDetails }`, …).

### Cargo features

- One feature per API, in kebab-case (e.g. `namf-communication`), enabling that API's client, server
  and callback code. In `sbi-ext` and `sbi-mgmt` it also gates the API's data types; in `sbi-base` the data types
  are always compiled (see above). Cross-file dependencies enable the required features automatically.
  `default` enables none.
- `client` (default): typed HTTP clients. `server`: server traits plus the axum adapter.
- `all`: everything. It is very large (7,356 schemas), so use it for CI rather than applications.

---

## How OpenAPI maps to Rust *(planned)*

Full rules (in `docs/mapping-rules.md`):

| OpenAPI / 3GPP idiom | Rust |
|---|---|
| `object` with `properties` | struct; optional fields are `Option<T>` and skipped when `None` |
| `string` + `enum` | enum with `#[serde(rename)]` |
| `anyOf: [ enum-string, string ]` (3GPP extensible enum) | `ExtEnum` with a known variant and an `Other(String)` fallback, so unknown values do not fail parsing |
| `anyOf: [ T, NullValue ]` (`…Rm`) | `Nullable<T>`: absent / explicit `null` (remove) / value |
| `oneOf` / `anyOf` of schemas | untagged enum (tagged where a `discriminator` exists) |
| `allOf` | `#[serde(flatten)]` composition |
| `additionalProperties` | `HashMap<String, V>` |
| `format: date-time / byte / binary` | `chrono::DateTime<Utc>` / base64 bytes / `bytes::Bytes` |
| Recursive schemas | `Box<T>` on the back-edge |
| Keywords and odd names (`type`, `self`, `3GPP_ACCESS`) | renamed idents plus `#[serde(rename)]` |
| `multipart/related` | struct holding the JSON part and the binary parts by content-ID |
| `callbacks` | notification handler trait plus sender helper |

Schemas and `operationId`s are **namespaced per YAML file**. 562 schema names and 116 `operationId`s occur
in more than one 3GPP file, so they cannot be flattened into one module.

---

## Regenerating from the specs *(planned)*

Generated code is **committed**, so consumers need neither the generator nor the spec checkout.

```bash
git submodule update --init specs/5G_APIs   # fetch the 3GPP YAML
cargo xtask gen                              # regenerate all generated crates
cargo xtask check                            # regenerate to a temp dir and diff (CI gate)
cargo xtask stats                            # constructs, ref graph, collisions
```

To move to a newer 3GPP release (for example Rel-21):

```bash
git -C specs/5G_APIs fetch origin && git -C specs/5G_APIs checkout <REL-xx or commit>
cargo xtask gen && git diff --stat           # review what changed upstream
```

Every generated file starts with `// @generated by sbi-codegen from <file>@<commit> — DO NOT EDIT`. Fix
generator bugs in `crates/sbi-codegen`, or add a naming/type override in `codegen/crates.toml`, never in the
generated output.

---

## Roadmap

0. ✅ Bootstrap: Rust toolchain (1.100.0), workspace, submodule pinned at `a781a631`, CI, licence/NOTICE.
1. ✅ Spec analysis: all 495 files load; all `$ref`s resolve; ref graph and cycles measured. Crate grouping frozen in
   `codegen/crates.toml` and validated (acyclic) by `cargo xtask crates`.
2. ✅ `sbi-core` runtime (Nullable, ExtEnum, multipart/related, headers, URI/query, client transport, auth seam,
   axum helpers; 20 unit tests + 5 loopback tests). Deferred until the generator needs them: `validation`
   (newtype `validate()`), and callback helpers (generated per API on top of `SbiClient`).
3. ✅ Type generation for all 7,356 schemas (`cargo xtask gen`): 9,288 items in 3 crates, rustfmt-clean and
   reproducible (`cargo xtask check`). Verified by compiling every item (`cargo xtask verify`, 24 memory-sized
   slices) and by runtime semantics tests on real 3GPP types (Nullable, ExtEnum, flatten, untagged unions, renames).
   Rules: [`docs/mapping-rules.md`](docs/mapping-rules.md); workflow: [`docs/regenerating.md`](docs/regenerating.md).
4. ✅ Client generation for every service: 441 typed clients / 2,283 operations (`<module>::client`, feature
   `<module>` in `sbi-base`). Typed `Ok200`/`Created201`/`TemporaryRedirect307`… variants, standard problem responses
   collapsed into `Problem`, `Other` for undeclared statuses. Checked by `cargo xtask verify` (36 slices incl. clients)
   and an end-to-end test of the generated `Nnrf_NFManagement` client against a mock NRF.
5. Server traits, axum adapter, callbacks, examples.
6. Scale-out to all crates plus a facade crate; `tests/spec_coverage.rs` asserts every YAML file is mapped.
7. Docs, rustdoc links back to the spec files, and a release process.

Verification is built in: `cargo xtask check` (no drift), `cargo clippy -D warnings`, `cargo check` per crate
with `--all-features` and `--no-default-features`, golden tests for each mapping rule, serde round-trips of
spec examples, and an axum-server ↔ generated-client loopback test including a callback and a `ProblemDetails`
error path.

---

## Licence

Code in this repository: Apache-2.0 *(planned; see `LICENSE`)*. The OpenAPI definitions and the types
derived from them are © 3GPP Organizational Partners; see [`NOTICE.md`](NOTICE.md) and the upstream
repository, <https://forge.3gpp.org/rep/all/5G_APIs>, for their terms.
