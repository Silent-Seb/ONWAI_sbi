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
| `type: integer` | `i64`; `format: int32` → `i32` |
| `type: number` | `f64`; `format: float` → `f32` |
| `type: boolean` | `bool` |
| `type: string, format: binary` | `Vec<u8>` (only meaningful in multipart parts) |
| `type: array` | `Vec<T>` (no `items` → `Vec<serde_json::Value>`) |
| `type: object` with `properties` | `struct`; non-`required` → `Option<T>` + `default` + `skip_serializing_if` |
| `additionalProperties: <schema>` without `properties` | `HashMap<String, T>`; `true` → `HashMap<String, Value>` |
| `properties` **and** `additionalProperties` | struct + `#[serde(flatten)] additional_properties: HashMap<…>` |
| `object` with neither, or untyped `{}` | `serde_json::Value` |
| `enum` of strings | `enum` with `#[serde(rename)]` per variant (`Copy`, `Eq`, `Hash`) |
| `enum: [null]` (`NullValue`) | `()` |
| integer/number/boolean enums | the primitive (values are only documented, not enforced) |
| `nullable: true` property | `Option<T>` (explicit `null` reads as `None`) |
| `$ref` | the referenced type; same-crate `crate::m::types::T`, other crate `::sbi_base::m::types::T` |

## 3GPP idioms

| Idiom | Rust |
|---|---|
| `XxxRm`: `anyOf: [T, NullValue]` | `sbi_core::Nullable<T>`; fields use `Option<…>` + `with = "sbi_core::nullable::field"` so *absent*, *null* and *value* stay distinguishable |
| `XxxRm`: primitive with `nullable: true` (top-level schema) | `Nullable<primitive>` (same field treatment) |
| Extensible enum: `anyOf: [ {enum…}, {type: string} ]` | `sbi_core::ExtEnum<E>` — `Known(E)` or `Other(String)`; unknown values never fail to parse |
| `oneOf` / `anyOf` of schemas | `#[serde(untagged)] enum`, variants named after their types; order is the spec order |
| `discriminator` (2 files) | still untagged (the discriminating property is part of each member struct) |
| `allOf` | struct: `$ref` members that are objects become `#[serde(flatten)]` fields, inline members contribute their properties, `required` lists are merged |
| `allOf` with one member | the member itself |
| `oneOf`/`anyOf` *inside* `allOf` | dropped with a warning — in these specs it only expresses "at least one of these properties is required" |
| `allOf` member that is not an object | dropped with a warning (8 cases in Rel-20) |

## Recursion

A type that contains itself *by value* (directly, or through `Option`/`Nullable`/`ExtEnum`) has infinite
size. `boxing.rs` builds the by-value containment graph over **all modules** (cycles cross files in the kernel),
finds strongly connected components and wraps every by-value edge inside one in `Box`. Edges through `Vec`
and `HashMap` need no box. On Rel-20 no by-value cycle exists, so nothing is boxed; the pass is covered by a
unit test and will engage if a later release introduces one.

## Known limitations

- String formats are not mapped to richer types (`chrono`, `uuid`, URI newtypes): they stay `String`.
- Constraints (`pattern`, `minimum`, `maxLength`, …) are documentation only; there is no validation yet.
- Integer enums lose their allowed-values list (6 in Rel-20).
- Untagged unions try variants in spec order; structurally overlapping members can match the wrong variant.
