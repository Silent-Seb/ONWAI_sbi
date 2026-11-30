# OpenAPI → Rust mapping rules

Implemented in `crates/sbi-codegen/src/{naming,lower,boxing,emit}.rs`. All rules were derived from, and
checked against, the 495 files of the pinned 3GPP Rel-20 spec set (`cargo xtask stats`).

## Layout

| Spec file | Rust |
|---|---|
| `TS29518_Namf_Communication.yaml` | module `namf_communication` in the crate chosen by `codegen/crates.toml` |
| file whose module name is not unique (e.g. `TS29571_CommonData.yaml`) | module `ts29571_common_data` (spec number kept) |
| `components/schemas/Snssai` | `<module>::types::Snssai` |
| Anonymous inline schema (object, enum, union) | synthesised type named after its parent: `<Parent><Property>` |

Every file gets its own module because 565 schema names occur in more than one file.

## Names

| Source | Rule | Example |
|---|---|---|
| schema name | alphanumeric names keep their spelling (first letter upper-cased); other characters split words | `AmfFunction-Single` → `AmfFunctionSingle` |
| leading digit | prefix `_` | `5GCNfConnEcmInfo` → `_5GCNfConnEcmInfo` |
| property | `snake_case` (acronym-aware); `#[serde(rename = "…")]` whenever it differs | `nfInstanceID` → `nf_instance_id` |
| keyword | trailing `_` | `type` → `type_`, `self` → `self_` |
| enum value | words capitalised, `SCREAMING_SNAKE` lower-cased | `NON_3GPP_ACCESS` → `Non3GppAccess`, `3GPP_ACCESS` → `_3GppAccess` |
| collisions inside one scope | numeric suffix | `Foo`, `Foo2` |

Generated code spells every std/serde path fully (`::std::option::Option`, `::serde::Serialize`) so a schema
called `Option` or `Serialize` cannot shadow anything.

## Types

| OpenAPI | Rust |
|---|---|
| `type: string` | `String` (all string formats, including `date-time`, `byte`, `uri`, stay `String`) |
| `type: integer` | `i64`; `format: int32` → `i32`; a declared range that does not fit wins: `maximum` above `i32::MAX` → `i64` (`Uint32Rm` has `format: int32` with maximum 2^32-1), `minimum: 0` with `maximum` above `i64::MAX` → `u64` (`Uint64`) |
| `type: number` | `f64`; `format: float` → `f32` |
| `type: boolean` | `bool` |
| `type: string, format: binary` | `String`: in a JSON body octets can only appear as text and the spec does not name the encoding, so the value is kept as it is (`Binary`, `BinaryRm` of TS 29.571). Raw bodies and multipart parts are `&[u8]` / `MultipartRelated`, not fields |
| `type: array` | `Vec<T>` (no `items` → `Vec<serde_json::Value>`) |
| `type: object` with `properties` | `struct`; non-`required` → `Option<T>` + `default` + `skip_serializing_if` |
| `additionalProperties: <schema>` without `properties` | `HashMap<String, T>`; `true` → `HashMap<String, Value>` |
| `properties` **and** `additionalProperties` | struct + `#[serde(flatten)] additional_properties: HashMap<…>` |
| `object` with neither, or untyped `{}` | `serde_json::Value` |
| `enum` of strings | `enum` with `#[serde(rename)]` per variant (`Copy`, `Eq`, `Hash`) |
| unquoted `TRUE` / `FALSE` in a `type: string` enum | YAML reads them as booleans; the variant is the uppercase string `"TRUE"` / `"FALSE"` (5 enums in Rel-20, e.g. `WlanRtt`). Numbers in a string enum become their decimal text |
| `enum: [null]` (`NullValue`) | `()` |
| integer/number/boolean enums | the primitive (values are only documented, not enforced) |
| `nullable: true` property | `Option<T>` (explicit `null` reads as `None`) |
| `$ref` | the referenced type; same-crate `crate::m::types::T`, other crate `::sbi_base::m::types::T` |

## 3GPP idioms

| Idiom | Rust |
|---|---|
| `XxxRm`: `anyOf: [T, NullValue]` | `sbi_core::Nullable<T>`; fields use `Option<…>` + `with = "sbi_core::nullable::field"` so *absent*, *null* and *value* stay distinguishable |
| `anyOf: [string enum, NullValue, string]` (TS 29.512 `AfSigProtocol`, `MeteringMethod`, `ReportingLevel`) | `Nullable<ExtEnum<…Known>>`: removable *and* extensible (these were `Option<enum-or-unit-or-string union>`, where `null` became an absent field) |
| optional property with `nullable: true` (216 in TS 29: the `…Patch` and `…Rm` objects of TS 29.122, `payloadHdrReq` of TS 29.512; also next to a `$ref`) | `Option<Nullable<T>>` with `with = "sbi_core::nullable::field"`: a merge patch can send `null` to remove the attribute (as `Option<T>` the null read as absent). Required ones stay `Option<T>`; a target that is `…Rm` already is not wrapped twice |
| `XxxRm`: primitive with `nullable: true` (top-level schema) | `Nullable<primitive>` (same field treatment) |
| Extensible enum: `anyOf: [ {enum…}, {type: string} ]` | `sbi_core::ExtEnum<E>` — `Known(E)` or `Other(String)`; unknown values never fail to parse |
| `oneOf` / `anyOf` of schemas | `#[serde(untagged)] enum`, variants named after their types; spec order, except that a member whose `required` properties are a strict subset of a later member's is moved after it (serde takes the first member that parses and ignores unknown keys, so `NfTypeCond {nfType}` would otherwise swallow `NfGroupCond {nfType, nfGroupId}`; the specs separate them with `not: required`, which is not modelled; 18 files in Rel-20) |
| `discriminator` (2 files) | still untagged (the discriminating property is part of each member struct) |
| `allOf` | struct: `$ref` members that are objects become `#[serde(flatten)]` fields, inline members contribute their properties, `required` lists are merged |
| `allOf` member that declares a property another member (or the schema) declares too | its properties are merged into the struct instead of flattened (11 schemas in Rel-20, e.g. `QoEMetricsCollection`, `NotificationData.nfProfile`); the later declaration wins, `required` lists are merged. Flattening would send the key to one side only and write it twice |
| `allOf` with one member | the member itself |
| `allOf: [ {$ref: T}, {readOnly: true, description: …} ]` (one `$ref`, the rest only annotations) | `T` itself (3GPP's way to describe a property; 17 in Rel-20: `ResourceId`, `Url`, `Altitude`, `CmcdStreamType`, …). Reading it as a struct made an empty object of a string or a number |
| `oneOf`/`anyOf` *inside* `allOf` | dropped: in 43 of 44 cases it only expresses "at least one of these properties is required" (silent); the one with real alternatives (`AreaScope` in TS 28.623) is dropped with a warning |
| `allOf` member that is not an object | dropped with a warning (8 cases in Rel-20) |

## Operations (clients)

Each file with `paths` gets `<module>/client.rs` with a `<Module>Client<T, A>` and one `async fn` per operation.
`<module>::BASE_PATH` (`servers[0].url` after `{apiRoot}`) and `<module>::SCOPE` (first OAuth2 scope of the root
`security`) are module constants. Path items that are `$ref`s to other files (175, the TS 26 aggregator files and
`Nudr_DR`) are skipped: the operations live in the referenced files' own clients. A referenced file that has no `servers`
(TS 29.505 `subscription_data`, TS 29.519 `policy_data`, `application_data`, `exposure_data`, TS 29.506 `aiot_data`)
takes the `BASE_PATH` of the file that lists its paths (`/nudr-dr/v2` from TS 29.504), provided those files agree.

| Spec | Rust |
|---|---|
| `operationId` | method name in `snake_case` (no id: derived from method + path) |
| path parameter | positional argument (`&str` for strings, `&T` otherwise), in template order; a path template naming an undeclared parameter gets a synthesised `&str` argument (the specs occasionally forget one) |
| required query/header parameter | positional argument after the path parameters |
| optional query/header parameters | fields of `<Op>Options` (`Default`), passed as the last argument |
| query array, `explode: true` (default for `form`) | `?a=1&a=2` |
| query array, `explode: false` | `?a=1,2`: the comma between elements is written as is (RFC 6570), a comma inside an element as `%2C`; routers split the decoded value, so `a%2Cb` is read too |
| path parameter that is an array (`style: simple`) | `/a,b` (`sbi_core::uri::list_to_string`; the router splits at `,`). A `$ref` to an array alias counts as an array in every position |
| parameter with `content: application/json` | compact JSON text |
| request body | `body: &T`; several media types → `<Op>Body` enum (`Json`, `JsonPatch`, `MergePatch`, `Multipart`, `Binary`); optional body → `Option<…>` |
| `multipart/related`, `multipart/mixed`, `multipart/parallel` | `&sbi_core::multipart_related::MultipartRelated` (first part + further parts; the subtype is kept: `Request::multipart_as`, `serve::multipart_reply_as`; only `related` writes `type`/`start`). `mixed` is TS 29.598 `Nudsf_DataRepository` records |
| other media types (`octet-stream`, `x-pem-file`, `*/*`, a form without a schema) | `&[u8]` / `Vec<u8>`; the caller encodes. A media range (`*/*`) is sent as `application/octet-stream` |
| `application/x-www-form-urlencoded` with a schema (the NRF access token request, TS 29.510; CAPIF token request, TS 29.222; TS 26.510/26.512 cache purge) | the schema's type, sent and read through `sbi_core::form`. Per property: scalars and (extensible) enums are text, an array is repeated `name=value` pairs (`style: form, explode: true`, the OpenAPI default), a property whose `encoding` says `contentType: application/json` is JSON text, and an object (no rule in the specs) is JSON text too. A space is written `%20` and read as `+` or `%20`; a malformed number or boolean is a `400` naming the field, a JSON body is `415` |
| response | `<Op>Response` enum, one variant per declared 1xx–3xx status and per 4xx/5xx status that has its own (non-problem) body, e.g. `Ok200`, `Created201`, `TemporaryRedirect307`; each holds `Reply<B>` (headers + typed body) |
| several media types for one status | `<Op><Variant>Body` enum chosen by the response `Content-Type` |
| standard 4xx/5xx with `application/problem+json` | **collapsed** into one `Problem(ProblemReply<ProblemDetails>)` variant (decoded problem details + raw body); 25,451 repeated `$ref`s to the shared responses would otherwise bloat every operation |
| any status the operation does not declare | `Other(Response)` — never an error, so servers adding statuses do not break clients |
| `default` response | documentation only; handled by `Problem` / `Other` |

## Provider side (servers) and callbacks

Each module with operations has four files: `ops.rs` (options structs, body enums, `<Op>Response` enums — shared),
`client.rs`, `server.rs`, and `types.rs`. `server.rs` (crate feature `server`, which enables `sbi-core/axum`) contains:

| Generated | Meaning |
|---|---|
| `trait <Module>Service` | one `fn <op>(&self, args…) -> impl Future<Output = <Op>Response> + Send` per operation; **default body answers `501`**, so implement only what your NF provides |
| arguments | owned values: path params, required query/header params, the body (`T`, the body enum, `MultipartRelated`, `Vec<u8>`; `Option<…>` if optional), then `<Op>Options` for the optional ones |
| return value | the *same* `<Op>Response` enum a client receives; `into_outgoing()` encodes it (status from the variant, headers from `Reply`, body by media type; `Problem` serialises the typed `ProblemDetails`) |
| request parsing | `sbi_core::serve::Incoming`: path/query/header values parse as a string first, then as JSON text (numbers, bools); arrays follow `explode`/CSV; `content: application/json` parameters use the `*_json` accessors; malformed input → `400` problem, wrong media type → `415` |
| `fn router(Arc<S>) -> axum::Router` | all routes, nested under the service's `BASE_PATH` |
| path templates | each segment with a placeholder is captured whole (`{sbi_segN}`) and split by the template inside the handler, so `/{className}={id}` (TS 28.532: two placeholders in one segment, which axum rejects) works, and templates that differ only in a placeholder name share one route |

Callbacks (`callbacks:` of an operation; 359 in Rel-20) are notifications the *producer* sends to a URI the *consumer*
put in a request body:

| Generated | Meaning |
|---|---|
| `<Module>Notifier<T, A>` (in `client.rs`) | one method per callback, `async fn <name>(&self, callback_uri: &str, body, options)`; the method is named after the `operationId`, else after the callback key (`onNFStatusEvent` → `on_nf_status_event`) |
| `trait <Module>Notifications` (in `server.rs`) | receiver side, same shape as the service trait, default `501` |
| `fn callback_router(Arc<S>) -> axum::Router` | mounts each callback at `/<method name>`; publish the full URL of that route as the callback URI. A callback whose expression fixes a path after the URI (39 in Rel-20, e.g. `{$request.body#/notificationUri}/update`) is mounted at that path instead, and the generated notifier appends it to the `callback_uri` it is given, so a standard peer interoperates. Two callbacks with the same fixed path and method: the first gets it, the other falls back to `/<method name>` |

**OAuth2 on the provider side.** `router(service)` does not enforce OAuth2. `router_with(service, authorizer)` calls
`authorizer.authorize(&headers, SCOPES_<OP>)` before every operation, where `SCOPES_<OP>` is the list of scope sets the spec
accepts for it (`security:` of the operation, else the document's; alternatives without scopes — OAuth2 is optional in
3GPP — and non-OAuth2 schemes are omitted). Any one set suffices. Implement `sbi_core::serve::ScopeAuthorizer` to validate the
access token (JWT signature, audience, scopes) the way your deployment does; the library deliberately does not pick a token
format. Callback receivers are not guarded.

## Recursion

A type that contains itself *by value* (directly, or through `Option`/`Nullable`/`ExtEnum`) has infinite
size. `boxing.rs` builds the by-value containment graph over **all modules** (cycles cross files in the kernel),
finds strongly connected components and wraps every by-value edge inside one in `Box`. Edges through `Vec`
and `HashMap` need no box. On Rel-20 no by-value cycle exists, so nothing is boxed; the pass is covered by a
unit test and will engage if a later release introduces one.

## Known limitations

- A schema with `properties` next to a `oneOf`/`anyOf` whose members are real schemas (5 in TS 28.572) loses its
  properties; `required`-only alternatives (506 schemas) are recognised as validation and ignored. **Future work**
  (management plane, low priority): model it as a struct plus a `#[serde(flatten)]` union. 11 schemas are affected
  once embedding schemas are counted (`codegen/roundtrip-known.txt`).

- `ReqwestTransport::new()`/`h2c()` time out after 10 s (connect) and 60 s (whole request); use `from_builder` for other values (a builder passed there is used as given, so it has no timeout unless it sets one).
- A client asks its `TokenProvider` for `<module>::SCOPE`, except for an operation whose own `security` does not accept it (101 operations in 27 files, nearly all TS 26, which list only per-operation scopes such as `content-hosting-configuration_create`): that one asks for the first scope of its first alternative. The `SCOPE` constant of such a module is only the first operation's scope.
- Provider side, a `+` in a query string is read as a space (what Go, Python `requests`, HTML forms and most servers do); a plus that means a plus must be sent as `%2B`, which the generated clients do.
- Structs with a property that carries a bearer token or key material (`access_token`, `client_secret`, `kausf`, `ck`/`ik`, `encPermanentKey`, `keyVal` (K_AMF), `msk`/`mtk`, `xres`, …; the list is `emit::SENSITIVE_PROPERTIES`, 31 names, 31 structs in Rel-20) have a hand-written `Debug` that prints it as `<redacted>`. `Serialize` and the field values are unchanged, and other types (and any property not in the list) still derive `Debug`, so do not log whole messages without checking.
- The raw HTTP messages (`Request`, `Response`, `ProblemReply`, `Incoming`, `QueryParams`) print their bodies as `<N bytes>`, query values as `<redacted>` and the credential headers (`Authorization`, `Cookie`, `3gpp-Sbi-Access-Token`, `3gpp-Sbi-Client-Credentials`) as `<redacted>` (`sbi_core::redact`); an access token response or a `client_assertion` form otherwise ended up in a log through `{:?}`.
- Generated routers read at most 16 MiB of request body (`sbi_core::server::DEFAULT_BODY_LIMIT`) and answer a larger one with a `413` problem; raise it with `router.layer(axum::Extension(sbi_core::server::BodyLimit(n)))`.
- String formats are not mapped to richer types (`chrono`, `uuid`, URI newtypes): they stay `String`.
- Constraints (`pattern`, `minimum`, `maxLength`, …) are documentation only; there is no validation yet.
- Integer enums lose their allowed-values list (6 in Rel-20).
- Untagged unions try variants most-specific-first (members with more required properties before members they contain, see above). When two members share their required set (often none: TS 29.510 `ConditionItem` / `ConditionGroup`, the TS 28 NRM wrappers) the order cannot tell them apart, and an all-optional member accepts every object. Such a union (62 in Rel-20) gets a hand-rolled `Deserialize` that tries the member declaring most of the instance's keys first, ties in spec order (`sbi_core::union_support::by_overlap`). Remaining limit: two members that declare the same keys (identical shapes, e.g. the ten `*Single` wrappers of `ResourcesGenericNrm`) are still told apart only by spec order, and an instance with keys no member declares goes to the first member.

### Provider side (generated axum routers)

- `router()` performs **no authentication** (it uses `AllowAll`); use `router_with` and a `ScopeAuthorizer` that
  validates the bearer token. The spec's scope sets are passed in, token validation is yours.
- Request bodies are limited to 16 MiB (`server::BodyLimit` changes it); a larger one is answered with a `413`
  `application/problem+json`. A path nobody serves (`404`) and a method the path does not support (`405`, with
  `Allow`) are answered with `application/problem+json` too (`server::with_problem_errors`, which `router()`
  and `callback_router()` apply).
- The `ScopeAuthorizer` runs inside the operation's handler, i.e. after the body (up to the limit) has been read:
  an unauthenticated peer can make the router buffer up to 16 MiB per request. To reject earlier, put token
  validation in a layer in front of the router (`router.layer(...)`) and/or lower `BodyLimit`.
- The service root (spec path `/`, only `TS29522_MoLcsNotify` has one under a base path) answers at
  `<base>` and at `<base>/`; the spec appends `/` to the base path, axum nests it without.

### Client side (`sbi-core`)

- **Server variables in the base path.** Seven TS 28 services (e.g. `ProvMnS`: `/ProvMnS/{MnSVersion}/{URI-LDN-first-part}`)
  have placeholders in `BASE_PATH`, and the specs give no usable default. Their generated clients have
  `with_variable("MnSVersion", "v1")`; a request is refused with an error naming the missing variable instead of
  being sent to a URL containing `{MnSVersion}`.

- `ReqwestTransport` reads a response body into memory, at most 16 MiB (`DEFAULT_MAX_RESPONSE_BODY`; change it with
  `with_max_response_body`): a longer one ends the call with `Error::ResponseTooLarge` instead of filling the
  memory (a callback URI is chosen by the peer). For TLS roots or client certificates build your own
  `reqwest::ClientBuilder` and pass it to `ReqwestTransport::from_builder` (timeouts: see above).
- `Content-Encoding: gzip` (TS 29.500 clause 6.9, TS 29.510 clause 6.1.2.2.3; 17 operations declare a `Content-Encoding` and
  15 an `Accept-Encoding` header): generated routers undo `gzip` / `x-gzip` / `identity` on a request body before the handler
  sees it (the handler gets the plain bytes and no `Content-Encoding`), cap the *decompressed* size at the body limit (`413`),
  answer a damaged stream with `400` and any other coding with `415`. `ReqwestTransport` does the same for a response (also
  when the caller set `Accept-Encoding` itself, which stops reqwest from decompressing) and fails with `Error::ContentEncoding`
  for a coding it cannot undo. Answers are not compressed by the router. The client compresses a request body that declares
  `Content-Encoding: gzip` (the `content_encoding` option of the operation) in `SbiClient::execute`; the body of a `Request` is
  always the plain one, so never compress it yourself. A custom `Transport` has to decode a response on its own
  (`sbi_core::encoding::decode_body`).
- Reading a response: a redirect (3xx) with an empty body is still the redirect (`Response::json_or_empty` reads `{}`;
  `Location` is in `Reply::headers`). A typed 3xx/4xx/5xx variant whose body is not the declared type (an HTML page from a proxy, an
  error without the spec's body) comes back as `Other(Response)` with its status, headers (`Location`) and raw body,
  not as a decode error. A 2xx whose body does not decode is
  still an error.
- Path parameters: every `{placeholder}` of a path gets a parameter. When the spec declares it under another name
  (TS 29.505 `{ueGroupId}` vs `externalGroupId`, 3 operations) the lone unmatched declared path parameter is used for
  it; when it is not declared at all (TS 29.175, 29.369, 29.506; 5 operations) it is a `string`. A declared path
  parameter without a placeholder is dropped. Each case is a generator warning. Without this the client of those
  8 operations failed on every call and their router answered `400`.
- A path that ends in `/` in the spec (`…/network-assistance-sessions/`, three TS 26 paths) is sent with that
  slash; every other path is sent without a trailing one.
- A `Notifier` posts to a callback URI taken from a message body, i.e. a value the peer chose. It calls the
  `TokenProvider` with the scope `""`, so a provider that returns a token for every scope would send that token to
  whatever URI the peer supplied. Return `None` for the empty scope, or check the URI first.
