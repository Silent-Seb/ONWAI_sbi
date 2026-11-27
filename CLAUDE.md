# ONWAI_sbi — notes for Claude Code

Rust library for the 3GPP 5G Service Based Interfaces, generated from the 3GPP OpenAPI YAML
(<https://forge.3gpp.org/rep/all/5G_APIs>, pinned in `codegen/spec-source.toml`). Read `README.md` first
(layout, usage, "Regenerating from the specs" tutorial), then `docs/architecture.md`.

## Rules of the repo
- `crates/sbi-base`, `sbi-ext`, `sbi-mgmt` are **generated and committed**. Never edit them by hand: fix
  `crates/sbi-codegen` or `codegen/crates.toml`, run `cargo xtask gen`, and `cargo xtask check` must report
  "generated code is up to date".
- The YAML specs are the **git submodule** `specs/5G_APIs`, pinned to the commit in `codegen/spec-source.toml`
  (`git submodule update --init specs/5G_APIs`). Override with `SBI_SPECS=/path/to/5G_APIs` or `--specs <dir>`.
- Hand-written crates: `sbi-core` (runtime), `sbi-codegen` (generator), `xtask`, `onwai-sbi` (facade).
- After changing the generator: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`
  (hand-written crates), `cargo test -p sbi-core -p sbi-codegen`, `cargo xtask check`.
- Exact-text Python replaces silently no-op after rustfmt reformatting: assert the replacement or use an editor.

## Deferred work (decided 2026-11-24: do all of it once a bigger machine is available)
The first machine had 1.85 GB RAM and could not compile `sbi-base` whole (hours of swapping); it was verified
in memory-sized slices (`cargo xtask verify`, `cargo xtask verify-tests`) instead. On a machine with enough RAM
(roughly 8 GB or more), work through this list:

1. **Full compile and tests.** `cargo test --workspace --all-features` and
   `cargo clippy --workspace --all-targets --all-features -- -D warnings` have never run on the whole generated
   crates (including `crates/sbi-base/tests/*.rs`, `crates/sbi-ext/tests/*.rs`). Run them locally, then check the
   first GitHub Actions run (`.github/workflows/ci.yml`, which also fetches the pinned specs); consider splitting
   the heavy build into its own cached job. Also try `--no-default-features` per crate.
2. **Golden/snapshot tests for the generator.** 3–4 small fixture specs (extensible enum, `Rm` nullable, `allOf`,
   `multipart/related`, callback) with expected output, so a generator change shows a small diff instead of
   only `cargo xtask check` over 2,319 files.
3. **`xtask` tests**, e.g. specs-path resolution (`--specs`, `SBI_SPECS`, default).
4. **Deserialise example JSON from the 3GPP YAMLs** for key types (NFProfile, Snssai, PlmnId,
   SmContextCreateData) to check real 3GPP messages parse.
5. **`spec_coverage` must fail, not skip,** when the `CI` environment variable is set and the specs are missing
   (`crates/sbi-codegen/tests/spec_coverage.rs`).

Other open items: runnable `examples/`, `CHANGELOG`/`CONTRIBUTING`, package metadata (`repository`, `readme`;
`publish = false` for now), richer string formats (`chrono`/`uuid`), constraint validation, and the 41 generator
warnings (5 TS 28.572 `properties` + `oneOf` schemas, `AreaScope`, `allOf` members that are not objects).
