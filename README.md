# ONWAI_sbi

Rust types, clients and server traits for the **3GPP 5G Service Based Interfaces (SBI)** — the HTTP/JSON
APIs that network functions (NFs) in the 5G Core use to talk to each other (AMF, SMF, UDM, PCF, NRF,
AUSF, UDR, NSSF, CHF, NWDAF, NEF, …).

The library is **generated from the official 3GPP OpenAPI specifications**, not transcribed by hand, so it
can follow each 3GPP release by re-running the generator.

> **Status: pre-alpha.** Phases 0–6 are done: workspace and pinned (non-vendored) spec source; spec analysis tooling
> (`cargo xtask stats | crates`); the hand-written **`sbi-core` runtime**; and the **generator**, which turns
> all 495 spec files into three crates:
> 7,356 schemas as serde types, **441 typed async clients (2,283 operations)**, **provider-side service traits with
> axum routers**, and **359 callbacks** (a notifier to send them, a trait + router to receive them).
> Every generated item, client, server and callback compiles (the whole workspace builds with `--all-features`, clippy `-D warnings` is clean), and clients, servers and callbacks are exercised end-to-end against each
> other (see *Verification*). Provider-side OAuth2 is a hook (`router_with` + `ScopeAuthorizer`, fed with the spec's scope sets); token validation is yours. Not done yet: richer string formats
> (`chrono`/`uuid`), constraint validation, and a first release. What changed is in [`CHANGELOG.md`](CHANGELOG.md), how to work on the library in
> [`CONTRIBUTING.md`](CONTRIBUTING.md).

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

The YAML files are included as a **read-only git submodule** at `specs/5G_APIs`, pinned to one commit (also
recorded in [`codegen/spec-source.toml`](codegen/spec-source.toml)). The repository stores only that pointer, so
upstream changes never enter this history until the pin is moved deliberately. They are the single source of
truth, and nothing in the generated code is edited by hand.

© 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved. The 3GPP
copyright notice and the provenance of the specs are kept in [`NOTICE.md`](NOTICE.md). The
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

## Repository layout

```
ONWAI_sbi/
├── README.md
├── LICENSE                      # Apache-2.0 (code)
├── NOTICE.md                    # 3GPP copyright + spec provenance + pinned commit
├── CHANGELOG.md
├── CONTRIBUTING.md
├── Cargo.toml                   # workspace
├── rust-toolchain.toml
├── .gitmodules                  # specs/5G_APIs -> forge.3gpp.org/rep/all/5G_APIs (REL-20, pinned)
├── specs/
│   └── 5G_APIs/                 # git submodule: the 3GPP YAML source (read-only)
├── codegen/
│   ├── spec-source.toml         # upstream URL, branch and pinned commit of the 3GPP YAML
│   └── crates.toml              # spec file -> crate/module/feature mapping and naming overrides
├── crates/
│   ├── sbi-core/                # hand-written runtime shared by all generated code
│   ├── sbi-codegen/             # the generator: load -> resolve $refs -> IR -> emit Rust
│   ├── xtask/                   # `cargo xtask gen | check | verify | verify-tests | crates | stats | list`
│   ├── sbi-base/                # GENERATED: the 122-file mutually-referencing "kernel" (see below)
│   ├── sbi-ext/                 # GENERATED: the other 367 files — NEF/CAPIF exposure, SA6 edge/SEAL/V2X/UAS, AI/ML, 5GMS, ...
│   ├── sbi-mgmt/                # GENERATED: 6 acyclic TS 28 management (MnS) files
│   └── onwai-sbi/               # facade crate: re-exports everything behind feature flags; examples/
├── docs/                        # architecture, mapping rules, regenerating / new releases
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
sbi-base/src/nnrf_nf_management/
├── mod.rs      # BASE_PATH ("/nnrf-nfm/v1"), SCOPE ("nnrf-nfm"), spec reference
├── types.rs    # components/schemas -> structs / enums
├── ops.rs      # per operation: <Op>Options, request-body enum, <Op>Response enum (from_response / into_outgoing)
├── client.rs   # NnrfNfManagementClient<T, A> (+ NnrfNfManagementNotifier for callbacks)
└── server.rs   # trait NnrfNfManagementService + router(); trait …Notifications + callback_router()
```

---

## Usage

The generated crates are not published yet; use them as path/git dependencies of this workspace. Feature names are the
module name in kebab-case (`nnrf-nf-management`).

```toml
[dependencies]
sbi-base = { path = "crates/sbi-base", features = ["nnrf-nf-management", "server"] }
sbi-core = { path = "crates/sbi-core", features = ["reqwest"] }
```

**Consume a service** (adapted from `crates/sbi-base/tests/client_loopback.rs`):

```rust
use sbi_base::nnrf_nf_management::client::NnrfNfManagementClient;
use sbi_base::nnrf_nf_management::ops::{GetNfInstanceOptions, GetNfInstanceResponse};
use sbi_core::client::ReqwestTransport;

let nrf = NnrfNfManagementClient::new(ReqwestTransport::new()?, "https://nrf.example.com")
    .with_auth(my_token_provider);                       // optional OAuth2 (`sbi_core::auth::TokenProvider`)
match nrf.get_nf_instance("4947a69a-…", &GetNfInstanceOptions::default()).await? {
    GetNfInstanceResponse::Ok200(reply) => println!("{:?}", reply.body),            // typed NFProfile
    GetNfInstanceResponse::TemporaryRedirect307(r) => println!("{:?}", r.headers["location"]),
    GetNfInstanceResponse::Problem(p) => println!("{} {:?}", p.status, p.details), // any other 4xx/5xx
    GetNfInstanceResponse::Other(raw) => println!("undeclared status {}", raw.status),
}
```

**Provide a service** (adapted from `crates/sbi-base/tests/server_roundtrip.rs`):

```rust
use sbi_base::nnrf_nf_management::ops::{GetNfInstanceOptions, GetNfInstanceResponse};
use sbi_base::nnrf_nf_management::server::{NnrfNfManagementService, router};

struct MyNrf { /* … */ }
impl NnrfNfManagementService for MyNrf {
    // implement what you provide; every other operation answers 501 Not Implemented
    async fn get_nf_instance(&self, id: String, options: GetNfInstanceOptions) -> GetNfInstanceResponse { /* … */ }
}
let app = router(std::sync::Arc::new(MyNrf { /* … */ }));        // axum::Router, nested under /nnrf-nfm/v1
axum::serve(listener, app).await?;
```

**Notifications** (callbacks; `crates/sbi-base/tests/callbacks_roundtrip.rs`): the producer sends with
`NnrfNfManagementNotifier::on_nf_status_event(callback_uri, body, options)`; the consumer implements
`NnrfNfManagementNotifications` and mounts `callback_router(...)`.
Where the spec fixes a path after the registered URI (`{$request.body#/notificationUri}/update`, 39 callbacks), the router mounts
the callback at that path and the notifier appends it, so `callback_uri` is the registered value itself.

Handlers return the same `<Op>Response` enum a client receives, so a producer and a consumer written with this library
agree on encoding by construction.

### Runnable examples

Each runs on its own over the loopback interface (the first build compiles `sbi-base`, which takes minutes and several GB of memory):

```bash
cargo run -p onwai-sbi --example nrf_register            # a small NRF and its consumer: register, read back, 404, 501
cargo run -p onwai-sbi --example nf_status_notification  # a callback: the notifier and the receiving router
```

### Cargo features

- One feature per API, in kebab-case (e.g. `namf-communication`), enabling that API's client, server
  and callback code. Modules whose spec files reference each other in a cycle share one feature, named after the
  alphabetically first of them (16 of 367 modules in `sbi-ext`: `capif_security_api` is enabled by `capif-publish-service-api`;
  the generated `lib.rs` says so on each such module). In `sbi-ext` and `sbi-mgmt` it also gates the API's data types; in `sbi-base` the data types
  are always compiled (see above). Cross-file dependencies enable the required features automatically.
  `default` enables none.
- `server`: provider-side traits and axum routers (enables `sbi-core/axum`). Clients need no extra feature.
- `all`: everything. It is very large (7,356 schemas), so use it for CI rather than applications.

---

## How OpenAPI maps to Rust

Full rules (in `docs/mapping-rules.md`):

| OpenAPI / 3GPP idiom | Rust |
|---|---|
| `object` with `properties` | struct; optional fields are `Option<T>` and skipped when `None` |
| `string` + `enum` | enum with `#[serde(rename)]` |
| `anyOf: [ enum-string, string ]` (3GPP extensible enum) | `ExtEnum` with a known variant and an `Other(String)` fallback, so unknown values do not fail parsing |
| `anyOf: [ T, NullValue ]` (`…Rm`) | `Nullable<T>`: absent / explicit `null` (remove) / value |
| `oneOf` / `anyOf` of schemas | untagged enum, members ordered so the most specific one is tried first (a `discriminator` is a property of each member, so it stays untagged) |
| `allOf` | `#[serde(flatten)]` composition |
| `additionalProperties` | `HashMap<String, V>` |
| `format: date-time / byte / binary / uri` | `String` (the text is kept exactly as received; no `chrono` / `bytes` dependency) |
| Recursive schemas | `Box<T>` on the back-edge |
| Keywords and odd names (`type`, `self`, `3GPP_ACCESS`) | renamed idents plus `#[serde(rename)]` |
| `multipart/related`, `multipart/mixed` | `MultipartRelated`: the first (JSON) part and the further parts by content-ID, written with a boundary |
| `application/x-www-form-urlencoded` | the schema's struct, one `name=value` pair per property (arrays repeat, objects are JSON text) |
| array parameter | query `?a=1&a=2` or `?a=1,2` (`explode`), path `/1,2`; `Content-Encoding: gzip` bodies are decoded by routers and `ReqwestTransport` |
| `callbacks` | notification handler trait plus sender helper |

Schemas and `operationId`s are **namespaced per YAML file**. 565 schema names and 116 `operationId`s occur
in more than one 3GPP file, so they cannot be flattened into one module.

---

## Regenerating from the specs

Generated code is **committed**, so *using* the library needs neither the generator nor the specs. You only need
the steps below to regenerate (for example after a new 3GPP release) or to check that the committed code is current.

The 3GPP YAML files are a **git submodule** (`specs/5G_APIs`): the specs are updated often, so the repository pins
one commit instead of copying the files. The URL, branch and pinned commit are in
[`codegen/spec-source.toml`](codegen/spec-source.toml). Clone with `--recurse-submodules`, or fetch them afterwards
(step 2).

### Tutorial: generate the code

**1. Install the Rust toolchain.** The repository pins Rust 1.100.0 in `rust-toolchain.toml`; with
[rustup](https://rustup.rs) it is installed automatically on first use.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**2. Clone this repository together with the 3GPP YAML files** (<https://forge.3gpp.org/rep/all/5G_APIs>, the
`specs/5G_APIs` submodule). The generator reads the checked-out commit and writes it into the header of every
generated file, so the submodule must be a real checkout at the pinned commit (the default after cloning).

```bash
git clone --recurse-submodules https://github.com/Silent-Seb/ONWAI_sbi.git
cd ONWAI_sbi
# already cloned without the submodule?
git submodule update --init specs/5G_APIs
```

To use a checkout kept elsewhere, set `SBI_SPECS=/path/to/5G_APIs` or pass `--specs /path/to/5G_APIs` to any
`cargo xtask` command.

**3. Look at the specs** (optional): number of files, schemas, operations, cross-file `$ref`s, cycles.

```bash
cargo xtask stats
cargo xtask crates            # which YAML file goes into which crate (codegen/crates.toml)
```

**4. Generate.** This rewrites `crates/sbi-base`, `crates/sbi-ext` and `crates/sbi-mgmt` (about 2,300 files)
and prints a summary plus warnings for spec constructs that cannot be represented exactly.

```bash
cargo xtask gen
```

**5. Check the result.**

```bash
cargo xtask check             # regenerate in memory and diff against the working tree: "generated code is up to date"
cargo xtask verify            # compile every generated item in memory-sized slices (see Verification)
git diff --stat               # what changed compared with the committed code
```

Compiling the whole workspace with all features (`cargo test --workspace --all-features --no-run`) took 4 min 52 s
with an 11 GB peak on a 14-core, 30 GB machine. On a small host (a 1.85 GB machine thrashed for hours) use
`cargo xtask verify`, which compiles memory-sized slices instead.

**6. Commit** the regenerated crates together with the moved submodule pointer and the new commit id in `codegen/spec-source.toml`.

### Moving to a newer 3GPP release

```bash
git -C specs/5G_APIs fetch origin
git -C specs/5G_APIs checkout <REL-xx branch or commit>
git add specs/5G_APIs                     # moves the submodule pin
cargo xtask stats && cargo xtask crates   # new constructs? is the crate grouping still acyclic?
cargo xtask gen && git diff --stat        # review what changed upstream
```

Then update the commit in `codegen/spec-source.toml`, `NOTICE.md` and `crates/sbi-core` (`SPEC_COMMIT`,
`SPEC_RELEASE`). Details: [`docs/regenerating.md`](docs/regenerating.md).

Every generated file starts with `// @generated by sbi-codegen from <file>@<commit> — DO NOT EDIT`. Fix
generator bugs in `crates/sbi-codegen`, or add a naming/type override in `codegen/crates.toml`, never in the
generated output.

---

## Verification

| Check | Command | What it proves |
|---|---|---|
| generator rules | `cargo test -p sbi-codegen` | one fixture per mapping rule, operation lowering, callbacks, scope sets, **golden snapshots** of the emitted Rust (`UPDATE_GOLDEN=1` refreshes them), the spec-path resolution, and **every one of the 495 files generated exactly once** (needs the specs; fails instead of skipping when `CI` is set) |
| runtime | `cargo test -p sbi-core --all-features` | `Nullable`, `ExtEnum`, multipart/related, URI/query, request parsing, client↔server loopback, server variables of the base path, and **every path template of the 495 spec files can be mounted as a route** (needs the specs) |
| generated code is current | `cargo xtask check` | committed files equal generator output (CI gate) |
| generated code compiles | `cargo xtask verify` | every generated item, client, server and callback compiles — in memory-sized slices (the whole kernel needs ~11 GB of RAM to build at once) |
| every schema round-trips | `cargo xtask verify-roundtrip` | **all 7,356 schemas**: an instance is built from each, pushed through its generated type and compared as JSON (39 compile slices, ~6 min on 14 cores). Failures not listed in `codegen/roundtrip-known.txt` fail the run; `ROUNDTRIP_ONLY=module::Type … --slice N` prints one failure in full with the JSON paths that differ. Deeper passes with `--known codegen/roundtrip-known-branches.txt`: `SYNTH_BRANCH=n` (n = 1, 2, 3) builds the n-th member of every `oneOf`/`anyOf` (finds members that an earlier member shadows), `SYNTH_ENUM=n` the n-th value of every enumeration (wrong renames), `SYNTH_MIN=1` only the required properties (optional-field handling), `SYNTH_NULL=1` `null` for every removable attribute (the merge-patch "remove this" value). Not part of CI |
| dependencies are clean | `cargo deny check` (config: `deny.toml`) | no RustSec advisories, only permissive licences, no unknown registries or git sources (2026-11-29: all four checks ok; duplicate `syn`/`winnow` majors warn). Needs `cargo install cargo-deny`; CI runs it as the `deny` job |
| generated code behaves | `cargo test -p sbi-base --all-features` (needs ~11 GB RAM; `cargo xtask verify-tests` on small hosts) | real 3GPP types (`Nullable`, `ExtEnum`, flatten, unions, renames), generated client ↔ generated server, notifier ↔ receiver, OAuth2 guard, and instances built from the real schemas (NFProfile, SmContextCreateData, UeContextCreateData, …) round-tripping through the generated types, plus regression tests for bugs found by comparing the specs with the generated code (integer widths, `allOf` property clashes, union member order, the TS 28.532 router) |
| every operation is served | `cargo test -p sbi-base --all-features --test all_routers` (same for `sbi-ext`, `sbi-mgmt`; generated by `cargo xtask gen`) | every router and callback router can be built (axum panics on clashing routes), and **every one of the 2,283 operations and 359 callbacks answers at its spec path** through its generated router (never `404`/`405`) |

## Roadmap

0. ✅ Bootstrap: Rust toolchain (1.100.0), workspace, spec source pinned at `a781a631` (git submodule), CI, licence/NOTICE.
1. ✅ Spec analysis: all 495 files load; all `$ref`s resolve; ref graph and cycles measured. Crate grouping frozen in
   `codegen/crates.toml` and validated (acyclic) by `cargo xtask crates`.
2. ✅ `sbi-core` runtime (Nullable, ExtEnum, multipart/related, headers, URI/query, client transport, auth seam,
   axum helpers; unit, loopback and parser-robustness tests). Deferred until the generator needs them: `validation`
   (newtype `validate()`), and callback helpers (generated per API on top of `SbiClient`).
3. ✅ Type generation for all 7,356 schemas (`cargo xtask gen`): 9,308 items in 3 crates, rustfmt-clean and
   reproducible (`cargo xtask check`). Verified by compiling every item (`cargo xtask verify`, 24 memory-sized
   slices) and by runtime semantics tests on real 3GPP types (Nullable, ExtEnum, flatten, untagged unions, renames).
   Rules: [`docs/mapping-rules.md`](docs/mapping-rules.md); workflow: [`docs/regenerating.md`](docs/regenerating.md).
4. ✅ Client generation for every service: 441 typed clients / 2,283 operations (`<module>::client`, feature
   `<module>` in `sbi-base`). Typed `Ok200`/`Created201`/`TemporaryRedirect307`… variants, standard problem responses
   collapsed into `Problem`, `Other` for undeclared statuses. Checked by a full `--all-features` compile (and, on small hosts, `cargo xtask verify` slices)
   and an end-to-end test of the generated `Nnrf_NFManagement` client against a mock NRF.
5. ✅ Provider side: `<Module>Service` traits (default `501`), `router()` for axum, callbacks (`…Notifier`,
   `…Notifications`, `callback_router`). Verified by a generated client talking to a generated server over loopback.
   *Remaining:* runnable `examples/`.
6. ✅ All 495 files in 3 crates + `onwai-sbi` facade; `spec_coverage` test asserts every file is generated exactly once.
7. 🚧 Docs ([architecture](docs/architecture.md), [mapping rules](docs/mapping-rules.md), [regenerating](docs/regenerating.md)) done; still open: richer string formats, constraint validation, runnable examples, first release.

**Future work (deliberately deferred, management plane is a minor use case):** TS 28.572 (`plan_management`) schemas
that combine `properties` with a `oneOf`/`anyOf` of real alternatives. The generator keeps only one of the two, so
11 schemas do not round-trip (listed in `codegen/roundtrip-known.txt`). The fix is a struct for the properties with a
`#[serde(flatten)]` union for the alternatives. The core-network interfaces (TS 29.xxx) are not affected.

What has actually been run is listed under [Verification](#verification). The full (non-sliced) workspace compile,
clippy and the whole test suite run in GitHub Actions (`.github/workflows/ci.yml`) on every push.

---

## Licence

Code in this repository: Apache-2.0 (see [`LICENSE`](LICENSE)). The OpenAPI definitions and the types
derived from them are © 3GPP Organizational Partners; see [`NOTICE.md`](NOTICE.md) and the upstream
repository, <https://forge.3gpp.org/rep/all/5G_APIs>, for their terms.
