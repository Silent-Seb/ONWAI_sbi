# ONWAI_sbi

Rust types, clients and server traits for the **3GPP 5G Service Based Interfaces (SBI)** — the HTTP/JSON
APIs that network functions (NFs) in the 5G Core use to talk to each other (AMF, SMF, UDM, PCF, NRF,
AUSF, UDR, NSSF, CHF, NWDAF, NEF, …).

The library is **generated from the official 3GPP OpenAPI specifications**, not transcribed by hand, so it
can follow each 3GPP release by re-running the generator.

> **Status: pre-alpha / design stage.** The architecture below is the agreed plan. The workspace, the
> generator and the generated crates are not implemented yet, so nothing here can be built or depended on
> today. Sections marked *(planned)* describe the target state.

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
| Scope | **495 OpenAPI 3.0.x YAML files** (~10.9 MB, ~6,600 schemas, ~2,200 operations) |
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
- **Runtime support** (`sbi-core`, hand-written): `ProblemDetails` errors, OAuth2 client-credentials
  token provider with per-service scopes, `3gpp-Sbi-*` custom headers, `multipart/related` (binary N1/N2/SMS
  parts), `application/json-patch+json`, and base-path/`apiRoot` handling.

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
│   ├── sbi-common/              # GENERATED: TS29571 / TS29122 / TS28623 common data types
│   ├── sbi-5gc/                 # GENERATED: core NF services (Namf, Nsmf, Nudm, Npcf, Nnrf, Nausf, ...)
│   ├── sbi-exposure/            # GENERATED: NEF / CAPIF exposure APIs
│   ├── sbi-edge-vertical/       # GENERATED: SA6 edge, SEAL, V2X, UAS, NSCE, messaging
│   ├── sbi-aiml/                # GENERATED: AI/ML enablement, analytics, data/context management
│   ├── sbi-media/               # GENERATED: 5G Media Streaming / MBS (TS 26.xxx)
│   ├── sbi-mgmt/                # GENERATED: management models and MnS (TS 28.xxx)
│   └── onwai-sbi/               # facade crate: re-exports everything behind feature flags
├── examples/                    # NRF register/discover, AMF client, SMF server (axum), notifications
├── tests/                       # spec-coverage test and golden tests for the generator
├── fixtures/                    # tiny OpenAPI files, one per mapping rule
├── docs/                        # architecture, mapping rules, regenerating, adding a new release
└── .github/workflows/ci.yml
```

The split between crates is configured in `codegen/crates.toml`. The generator builds the cross-file
dependency graph (many APIs reference `TS29571_CommonData.yaml`, about 24,000 times) and fails if the
crate graph would not be acyclic.

### Layout of a generated API module

Each YAML file becomes one feature-gated module (`TS29518_Namf_Communication.yaml` → `namf_communication`).
If two files collapse to the same module name inside a crate (for example `CommonData`), the module name keeps
its spec prefix (`ts29571_common_data`).

```
sbi-5gc/src/namf_communication/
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
use onwai_sbi::sbi_5gc::nnrf_nfdiscovery::{NnrfNfDiscoveryClient, params::SearchNfInstancesParams};
use onwai_sbi::core::client::ReqwestTransport;

let nrf = NnrfNfDiscoveryClient::new(ReqwestTransport::new("https://nrf.example.com")?);
let found = nrf
    .search_nf_instances(SearchNfInstancesParams::new("AMF", "SMF"))
    .await?;
```

Provide a service:

```rust
use onwai_sbi::sbi_5gc::namf_communication::server::{NamfCommunicationService, router};

struct Amf;
impl NamfCommunicationService for Amf {
    // implement the operations you support; the rest return 501 / ProblemDetails by default
}

let app = router(Amf);                      // axum::Router
```

Operations return a per-operation response enum that mirrors the OpenAPI responses (`Ok200(T)`,
`NoContent204`, redirect `307`/`308` with `Location`, `Problem { status, ProblemDetails }`, …).

### Cargo features

- One feature per API module, in kebab-case (e.g. `namf-communication`). Cross-file dependencies enable
  the required features automatically. `default` enables none, which keeps compile times reasonable.
- `client` (default): typed HTTP clients. `server`: server traits plus the axum adapter.
- `all`: everything. It is very large (~6,600 schemas), so use it for CI rather than applications.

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

0. Bootstrap: Rust toolchain, workspace, submodule pinned at `a781a631`, CI, licence/NOTICE.
1. Spec analysis: load all 495 files; ref graph, cycles, unsupported constructs; freeze crate grouping.
2. `sbi-core` runtime (Nullable, ExtEnum, multipart/related, JSON-Patch, ProblemDetails, OAuth2, headers).
3. Type generation, starting with `sbi-common` (TS29571, TS29122), then all ~6,600 schemas.
4. Client generation, starting with `Nnrf_*`, `Namf_Communication`, `Nudm_SDM`, `Npcf_PolicyAuthorization`.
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
