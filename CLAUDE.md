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
  (clippy over the generated crates takes ~2 min), `cargo test --workspace --all-features`, `cargo xtask check`.
- Exact-text Python replaces silently no-op after rustfmt reformatting: assert the replacement or use an editor.

## Test and CI status (2026-11-27)
Done on the 30 GB / 14-core machine (full `cargo test --workspace --all-features` builds in ~5 min, ~11 GB peak):
1. Full compile, tests and `clippy --all-targets --all-features -D warnings` pass locally (it found one clippy error
   in a hand-written `sbi-base` test, now fixed).
2. Golden snapshots of the emitted Rust: `crates/sbi-codegen/tests/golden.rs` (refresh with `UPDATE_GOLDEN=1`).
3. Spec path resolution (`--specs` > `$SBI_SPECS` > `specs/5G_APIs`) is `loader::spec_dir`, unit-tested.
4. `crates/sbi-base/tests/spec_instances.rs` builds instances from the real schemas and round-trips them; it
   found the unquoted `TRUE`/`FALSE` string-enum bug (fixed in `lower.rs`).
5. `spec_coverage` fails instead of skipping when `CI` is set and the specs are missing.

Bugs found later by comparing the spec corpus with the generated code (all fixed, each with a regression test;
details in `docs/mapping-rules.md`): `Uint64`/`Uint32Rm` integer widths; `allOf` members that redeclare a sibling's
property are merged, not flattened; untagged unions try members with more required properties first (`SubscrCond`);
`prov_mn_s` router panicked (two placeholders in one segment, `add_route` now captures whole segments; every spec path
is registered in `sbi-core/tests/spec_routes.rs`); clients of 7 TS 28 services need `with_variable` for `{MnSVersion}`.
`cargo xtask verify-roundtrip` (all 7,356 schemas) found three more generator bugs, fixed: `format: binary` in JSON
(`Binary`) is `String`, not `Vec<u8>`; `allOf: [{$ref: T}, {readOnly, description}]` is `T` (17 properties were empty
structs); an `allOf` whose members were all dropped is `Value` (AreaScope). 21 schemas are still known failures
(`codegen/roundtrip-known.txt`, grouped with their cause).
Runtime limits found by probing (fixed, tested): generated routers answered a body over axum's silent 2 MiB default with a
plain-text `413`; they now read 16 MiB (`server::BodyLimit` to change) and answer with `problem+json`. `ReqwestTransport`
`new()`/`h2c()` had no timeout at all; they now use 10 s connect / 60 s total.
The five UDR data modules (`subscription_data`, `policy_data`, ...) had `BASE_PATH = ""` because the base path lives only in the
aggregator `TS29504_Nudr_DR.yaml`; they now inherit `/nudr-dr/v2` (`lower_ops::inherited_base_path`, mapping test).
Callbacks whose expression fixes a path (`{$request.body#/notificationUri}/update`, 39) used to be mounted at `/<operation name>`
and sent to the bare URI, so a standard peer got 404; now mounted at the suffix, notifier appends it (`emit_server::callback_routes`).
Client scopes: 101 operations (TS 26 mostly) list only per-operation OAuth2 scopes, but every client call asked for the module's
`SCOPE` (= the first operation's); `emit_client::scope_expr` now passes the operation's own scope when the module scope is not accepted.
`Debug` of generated structs would print tokens and keys; structs with a property in `emit::SENSITIVE_PROPERTIES` print `<redacted>`
(test `sbi-base/tests/debug_redaction.rs`). Extend the list when a new release adds such a property.

Found by the 2026-11-29 review (fixed, tests in `sbi-core` and `sbi-ext/tests/trailing_slash.rs`): `join_url` dropped the trailing `/`
of the three spec paths that have one (our own client got 404 from our own router); the service root `/` under a base path is served
at `<base>` and `<base>/`; unrouted paths / wrong methods are `problem+json` (`server::with_problem_errors`, applied by the generated
routers); `ReqwestTransport` reads at most 16 MiB of a response (`Error::ResponseTooLarge`). Realistic wire payloads of an AMF/SMF/UDM/NRF
exchange round-trip (`sbi-base/tests/wire_payloads.rs`). The 6 `application/x-www-form-urlencoded` request bodies (NRF access token request, ...) are typed (`sbi_core::form`, test `sbi-base/tests/access_token_form.rs`). Routers and `ReqwestTransport` undo `Content-Encoding: gzip` (`sbi_core::encoding`, capped at the body limit). `SbiClient::execute` compresses a request body whose `Content-Encoding` is gzip (test `sbi-base/tests/gzip_request.rs`).
Array parameters whose schema is a `$ref` to an array alias (`DatasetNames`, 8 query + 1 path, in Nudm_SDM, Nudm_UECM, Subscription_Data and Nhss_imsSDM) are written as lists (`dataset-names=AM,SMF_SEL`, path `a,b`), not as JSON text (`emit::is_list`, test `sbi-base/tests/array_parameters.rs`). The delimiter is a raw `,` (RFC 6570), elements are encoded one by one (`Query::push_values_csv`, `ENCODE_PATH`); routers read `%2C` too.
TS 29.598 `multipart/mixed` / `multipart/parallel` bodies are `MultipartRelated` with their subtype (they were raw bytes sent without a `boundary`), and a `*/*` body is written as `application/octet-stream` (test `sbi-ext/tests/multipart_mixed.rs`).
Generated routers of services that share a base path (6 modules under `/nudr-dr/v2`, 12 TS 26 ones) can be merged: `nest_base(router, base, serves_root)` adds the `{base}/` alias only for a service that has the path `/` (it used to panic in `Router::merge`; tests `sbi-base/tests/merged_routers.rs`, `sbi-ext/tests/merged_nudr_routers.rs`).
Later the same day: 8 operations whose path placeholder the spec does not declare (or names differently, TS 29.505 `{ueGroupId}` vs
`externalGroupId`) had a client that failed on every call and a router that answered 400; the generator now binds/declares them
(`lower_ops`, test `every_operation_has_exactly_the_path_parameters_its_path_names`). Redirects with an empty body and typed error
answers with an unusable body are answers, not decode errors (`Response::json_or_empty`). `xtask gen` refuses an empty or non-git spec
directory and a mass removal (`--force`). Debug redaction list is 31 names. Raw `Request`/`Response`/`Incoming` print no bodies, query values or credential headers (`sbi_core::redact`).
A `"` inside a string enum member is a spec typo and is dropped (TS 29.518 `FailureReason` `SECURITY_MODE_REJECT"`, the only one in TS 29). Independent checks of the TS 29 generated code against the YAML all agree (2026-11-30): fields vs `required`/`properties` of 3,008 plain object schemas (only deliberate difference: a required `nullable` property is an always-written `Option`), enum values of 903 enums, query parameters, request-body presence/`required`, 1xx-3xx statuses of 1,983 operations, and all 307 callbacks. The generated `tests/all_routers.rs` of each crate also sends hostile requests (broken JSON, wrong media types, garbage query, bad `Content-Encoding`; 10 bodies x 3 queries) to every operation and callback route: no panic, no 5xx but the default `501`, every error `application/problem+json` (holds for all 2,642 routes; each module has its own `ops_<n>()` function because one test function overflowed the stack). Path placeholders are filled with `x1` and `1` (a typed integer path parameter used to stop every request at the path, so its body was never read) and, with an empty and a `{}` body, with `%FF`, `%00`, `a%2Fb`, `%2e%2e`, `%20`, `%25zz` and an 8,000-character value: same result. The same file feeds every operation's and callback's `from_response` 280 hostile answers (statuses, media types, broken bodies): none panics. `cargo xtask verify-roundtrip`: 39/39 slices, 0 new failures.

`cargo deny check` (`deny.toml`) passes (advisories, licences, bans, sources); not in CI.

Method that worked: write a throwaway script over the YAML for one suspicious pattern, count the hits, then reproduce
one in a test before fixing. Unions whose members tie on required properties are ranked by the keys of the instance (`union_support`, 62 unions); still not fixed: members with identical shapes, and
form-exploded object/map query parameters (11, sent as one JSON value, the specs do not say how).

Also checked: `cargo check --no-default-features` passes for every crate (cargo prints an "unused dependency
`sbi-base`" manifest warning for `sbi-ext`/`sbi-mgmt` there, because without features no module uses it), and
`cargo xtask verify-tests --only sbi-base` runs the new `spec_instances` test on a slice (10 passed).
CI (`.github/workflows/ci.yml`) is green as of b713f5d (2026-12-01; the whole job now takes about 12 min). That was measured while the repo was private, on the
small 2-core / 7 GB runner (the repo is public since 2027-01-01 and gets a larger one; not re-measured): rustc needs 5.7-7.1 GB for `sbi-base`/`sbi-ext`, hence the 10 GB swapfile step (without it
clippy was killed with exit code 143) and `CARGO_INCREMENTAL=0` / `CARGO_PROFILE_DEV_DEBUG=0` (clean build ~2 GB
instead of tens of GB). Emulated locally (2 CPUs, 7 GB, 10 GB swap): clippy 4m30s, test 6m23s, xtask check 31s.

CI hardening (2026-11-29, seen running green on 2026-11-30): `permissions: contents: read`, actions pinned to commit
SHAs, `timeout-minutes: 90`, `concurrency` cancels a superseded run of the same ref.

Future work, deprioritised by the user (management plane is minor in their use): TS 28.572 `properties` + `oneOf`
(11 known round-trip failures in `plan_management`; do not start without being asked).

Runnable examples are in `crates/onwai-sbi/examples/` (listed in the README); add user-visible changes to `CHANGELOG.md`.

Other open items: `CONTRIBUTING`, package metadata (`repository`, `readme`;
`publish = false` for now), richer string formats (`chrono`/`uuid`), constraint validation, and the 28 generator
warnings (5 TS 28.572 `properties` + `oneOf` schemas, `AreaScope`, `allOf` members that are not objects).
