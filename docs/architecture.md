# Architecture

## Pipeline

```
specs/5G_APIs/*.yaml  ──►  loader ──► $ref resolver ──► file graph ──► partition (crates)
 (3GPP, pinned commit)        │
                              ▼
                  naming ─► lower (schemas, operations, callbacks) ─► boxing ─► emit ─► rustfmt ─► crates/*
```

| Stage | Module (`crates/sbi-codegen/src/`) | Notes |
|---|---|---|
| load | `loader` | all 495 YAML files in parallel; untyped `serde_yaml_ng::Value` documents |
| resolve | `refs` | `File.yaml#/pointer` and local refs, percent-decoded RFC 6901 pointers; all 57,462 `$ref`s resolve |
| graph | `graph`, `partition` | file dependency graph, strongly connected components, crate assignment (acyclic) |
| names | `naming`, `lower::build_names` | Rust identifiers; per-file modules because 565 schema names collide across files |
| lower | `lower` (schemas), `lower_ops` (operations, callbacks) | OpenAPI → IR (`ir`); 3GPP idioms (`…Rm`, extensible enums, `allOf` flatten) |
| box | `boxing` | breaks by-value type cycles across files (none in Rel-20; unit-tested) |
| emit | `emit` (types), `emit_client` (`ops.rs`, `client.rs`), `emit_server` (`server.rs`) | text → `syn` parse (validation) → `rustfmt` (pinned toolchain) |
| orchestrate | `generate` | writes `lib.rs`/`Cargo.toml` with SCC-derived features; `xtask gen | check` |
| verify | `slice` | memory-sized compile checks (`xtask verify`), kernel tests on a slice (`xtask verify-tests`) |

The generator is deterministic (sorted maps, fixed toolchain), so `cargo xtask check` can demand byte-identical output.

## Crates

```
sbi-core      hand-written runtime (no generated code depends on anything else)
sbi-base      GENERATED  122 mutually-referencing files (the kernel) – always compiled together
sbi-ext       GENERATED  367 files, depends on sbi-base; one Cargo feature per API (or per cyclic group)
sbi-mgmt      GENERATED  6 acyclic TS 28 files, depends on sbi-base
onwai-sbi     facade re-exporting the above behind features
sbi-codegen   the generator (library) ── xtask (CLI)
```

Why the kernel exists: 3GPP's `…CommonData` files are not leaves — `TS29571_CommonData` references `Nlmf_Location`,
`Npcf_PolicyAuthorization`, `Nudm_SDM` …, which reference it back. Cargo forbids cyclic crate dependencies, so every
strongly connected group of files must live in one crate (`cargo xtask crates` proves the grouping is acyclic). Splitting
`sbi-ext` by topic was tried and always produced crate cycles.

## Runtime (`sbi-core`) and how generated code uses it

| Concern | Runtime piece | Generated code |
|---|---|---|
| removable attributes | `Nullable<T>` + `nullable::field` | `…Rm` aliases and `Option<Rm>` fields |
| extensible enums | `ExtEnum<E>` | `type X = ExtEnum<XKnown>` |
| consumer | `Transport`, `SbiClient`, `Request`/`Response`, `Reply`, `ProblemReply`, `TokenProvider` | `<Module>Client`, `<Module>Notifier` |
| provider | `serve::{Incoming, QueryParams, *_reply}`, `server::{add_route, nest_base, with_problem_errors, BodyLimit}` (routers that share a base path, e.g. the Nudr data modules, can be `merge`d into one) | `<Module>Service`, `<Module>Notifications`, `router()`, `callback_router()` |
| wire formats | `multipart_related`, `headers`, `uri` | body enums, parameter encoding |

A handler returns the same `<Op>Response` enum a client receives; this symmetry is what the round-trip tests rely on.

## Response model

Success and redirect statuses, and error statuses with their own body, are enum variants. The standard
`application/problem+json` errors (25,451 `$ref`s to shared responses) collapse into one `Problem` variant, and
undeclared statuses become `Other`, so a producer adding a status never breaks a consumer.

## Verification strategy

1. Generator unit and fixture tests (`crates/sbi-codegen/tests/`): one tiny OpenAPI document per rule.
2. `spec_coverage`: every file generated exactly once.
3. `xtask check`: committed code equals generator output.
4. `xtask verify`: every generated item compiles (slices, because the kernel needs ~11 GB of RAM to compile at once).
5. `crates/*/tests/`: runtime semantics on real 3GPP types, realistic wire payloads, generated client ↔ generated server,
   notifier ↔ receiver (`cargo test --workspace --all-features` in CI, `xtask verify-tests` on small hosts).
6. `crates/*/tests/all_routers.rs` (generated): every router builds and every operation and callback answers at its spec
   path through its generated router.
7. `xtask verify-roundtrip` (not in CI): an instance of every one of the 7,356 schemas survives deserialise → serialise.
8. CI also builds the docs with warnings as errors (spec text becomes doc comments) and uses `--locked`; `cargo deny
   check` is run by hand.
