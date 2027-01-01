# Contributing

Please read [`README.md`](README.md) (what the library is, layout, regenerating) and [`CLAUDE.md`](CLAUDE.md) (the rules of the repo
and what is still open, written for any contributor, human or not) first. The short version:

## Scope

Types, clients, server traits and callbacks for the 5G Service Based Interfaces, and the runtime they share. No network function
logic and none of the non-HTTP protocols. If you want to grow the scope, open an issue first.

## Generated code is never edited

`crates/sbi-base`, `sbi-ext` and `sbi-mgmt`, their `Cargo.toml` files included, are generated from the 3GPP YAML and committed. To
change them, change the generator (`crates/sbi-codegen`) or `codegen/crates.toml`, run `cargo xtask gen`, and commit both.
`cargo xtask check` must say *generated code is up to date*. The YAML is the submodule `specs/5G_APIs`
(`git submodule update --init specs/5G_APIs`); see [`docs/regenerating.md`](docs/regenerating.md) for moving to another release.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo xtask check
cargo deny check        # `cargo install cargo-deny --locked`; not part of CI
```

CI runs all but the last on every push. The full build needs about 11 GB of memory; on a smaller host use `cargo xtask verify` and
`cargo xtask verify-tests`, which compile in slices.

## Tests

- A generator fix comes with a fixture or a test that fails without it, in `crates/sbi-codegen/tests/`. If the emitted text changes on
  purpose, refresh the snapshots (`UPDATE_GOLDEN=1 cargo test -p sbi-codegen --test golden`) and review the diff.
- A fix to how generated code behaves comes with a test in `crates/sbi-base/tests/` or `crates/sbi-ext/tests/`.
- After a change to how types are emitted, run `cargo xtask verify-roundtrip` (every schema; not part of CI). A new failure is a bug,
  not a line to add to `codegen/roundtrip-known.txt` unless its cause is explained there.
- Add a change a user would notice to [`CHANGELOG.md`](CHANGELOG.md).

## Data in tests

Use invented subscriber identities, addresses and node names. Do not commit tokens, keys or captures of real networks.

## Licence

Apache-2.0 (see [`LICENSE`](LICENSE)); contributions are accepted under the same licence. The 3GPP files and the text taken from them
are not covered by it (see [`NOTICE.md`](NOTICE.md)).
