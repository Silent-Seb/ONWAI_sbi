# Regenerating and verifying the generated crates

The generated crates (`sbi-base`, `sbi-ext`, `sbi-mgmt`) are committed. They are produced from the 3GPP OpenAPI
files of the upstream repository (<https://forge.3gpp.org/rep/all/5G_APIs>, pinned commit in
`codegen/spec-source.toml` / `NOTICE.md`), which are not vendored here: check them out into the git-ignored
`specs/5G_APIs` (or pass `--specs <dir>`). Never edit generated files: fix `crates/sbi-codegen` or `codegen/crates.toml`.

```bash
git clone --branch REL-20 https://forge.3gpp.org/rep/all/5G_APIs.git specs/5G_APIs   # once; git-ignored
# (or keep the checkout elsewhere and export SBI_SPECS=/path/to/5G_APIs)
git -C specs/5G_APIs checkout a781a631e6f0096224040e08b1dd2fd4bdd071b5               # pinned commit
cargo xtask gen                              # regenerate crates/sbi-{base,ext,mgmt}
cargo xtask check                            # regenerate in memory and diff against the committed files (CI gate)
cargo xtask crates [--files]                 # show/validate the file → crate assignment
cargo xtask stats                            # constructs, $ref graph, cycles, collisions in the specs
```

## Verifying the generated code

| Command | What it proves | Needs |
|---|---|---|
| `cargo test -p sbi-codegen` | the generator's mapping rules (fixtures in `crates/sbi-codegen/tests/mapping.rs`) | little |
| `cargo clippy/test --workspace --all-features` | the real crates compile and `crates/sbi-base/tests/` pass | **~6 GB RAM**, minutes |
| `cargo xtask verify` | every generated item compiles, checked in memory-sized slices | ~1.5 GB RAM, tens of minutes |
| `cargo xtask verify-tests [--only sbi-ext]` | every `crates/*/tests/*.rs` (JSON/multipart/query/callback/OAuth2 round trips, serde semantics) against a slice holding only the types it names (`//! slice-roots:` header) | ~1.5 GB RAM |

Why slices: `sbi-base` is ~5 MB of serde-derived source (about 3,300 types in 122 mutually-referencing spec files, which
cannot be split into several crates). rustc needs several GB to compile it in one go; on a 2 GB machine it thrashes
the swap for hours. `cargo xtask verify` takes the transitive closure of type references from root types, packs closed
sets into slices of at most `--max-items` (default 700) items, emits each into a throwaway crate under `target/slices/`
and runs `cargo check` on it. Slices overlap but together cover every item, so a green run means every generated item
compiles. (`cargo xtask verify --plan` prints the slice sizes; `--only N` checks one slice.)

## Moving to a new spec release

```bash
git -C specs/5G_APIs fetch origin && git -C specs/5G_APIs checkout <REL-xx or commit>
# update the pinned commit in codegen/spec-source.toml, NOTICE.md, README.md and sbi-core (SPEC_COMMIT / SPEC_RELEASE)
cargo xtask stats          # look for new constructs, cycles, collisions
cargo xtask crates         # the crate grouping must still be acyclic
cargo xtask gen && git diff --stat
```

## Writing a test for generated code

Put it in `crates/<generated crate>/tests/` and name the types it needs in a header so `verify-tests` can build a small slice:

```rust
//! slice-roots: nnrf_nf_discovery::@client, ts29571_common_data::Snssai
```

`module::@client` pulls in a module's client, server, callbacks and every type they use. Plain `cargo test` needs the same
features the test uses, so CI runs `cargo test --workspace --all-features`.
