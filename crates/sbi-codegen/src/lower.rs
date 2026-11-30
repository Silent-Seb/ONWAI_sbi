//! Lowering of OpenAPI `components/schemas` into the IR.
//!
//! See `docs/mapping-rules.md` (and the README table) for the rules; this file is their implementation.

use std::collections::{BTreeMap, HashMap, HashSet};

use rayon::prelude::*;

use crate::ir::{Field, Item, Kind, Module, Prim, Ty, TypeId, Variant};
use crate::loader::{Corpus, Value};
use crate::naming::{self, Registry, pascal, snake, variant};
use crate::partition::Plan;
use crate::refs::{RefTarget, percent_decode};

/// Module identity of one spec file.
#[derive(Debug, Clone)]
pub struct ModInfo {
    pub ident: String,
    pub crate_name: String,
}

/// Names that must be known globally before any schema is lowered (cross-file references).
#[derive(Debug, Default, Clone)]
pub struct Names {
    pub modules: BTreeMap<String, ModInfo>,
    /// `(file, schema name)` → Rust type name
    pub types: HashMap<(String, String), String>,
}

pub fn build_names(corpus: &Corpus, plan: &Plan) -> Names {
    let mut crate_of: HashMap<&str, &str> = HashMap::new();
    for (c, files) in &plan.crates {
        for f in files {
            crate_of.insert(f.as_str(), c.as_str());
        }
    }

    // module identifiers: unique across the whole corpus, spec-number prefixed on collision
    let parts: BTreeMap<&String, (String, String)> = corpus
        .files
        .keys()
        .map(|f| (f, naming::module_parts(f)))
        .collect();
    let mut count: HashMap<&str, usize> = HashMap::new();
    for (_, base) in parts.values() {
        *count.entry(base.as_str()).or_default() += 1;
    }
    let mut names = Names::default();
    for (file, (num, base)) in &parts {
        let ident = if count[base.as_str()] > 1 && !num.is_empty() {
            format!("ts{num}_{base}")
        } else {
            base.clone()
        };
        let crate_name = crate_of
            .get(file.as_str())
            .copied()
            .unwrap_or("sbi-ext")
            .to_string();
        names
            .modules
            .insert((*file).clone(), ModInfo { ident, crate_name });
    }

    for (file, f) in &corpus.files {
        let mut reg = Registry::new();
        if let Some(schemas) = schemas_of(&f.doc) {
            for k in schemas.keys().filter_map(Value::as_str) {
                names
                    .types
                    .insert((file.clone(), k.to_string()), reg.alloc(&pascal(k)));
            }
        }
    }
    names
}

fn schemas_of(doc: &Value) -> Option<&serde_yaml_ng::Mapping> {
    doc.get("components")?.get("schemas")?.as_mapping()
}

#[derive(Debug)]
pub struct Lowered {
    pub module: Module,
    pub warnings: Vec<String>,
}

pub fn lower_corpus(corpus: &Corpus, names: &Names) -> Vec<Lowered> {
    let files: Vec<&String> = corpus.files.keys().collect();
    files
        .par_iter()
        .map(|f| lower_file(corpus, names, f))
        .collect()
}

fn lower_file(corpus: &Corpus, names: &Names, file: &str) -> Lowered {
    let f = &corpus.files[file];
    let info = &names.modules[file];
    let home = corpus
        .files
        .get_key_value(file)
        .map(|(k, _)| k.as_str())
        .unwrap();
    let mut cx = Cx {
        home,
        creg: Registry::new(),
        root_security: f.doc.get("security"),
        res: Resolver {
            corpus,
            names,
            file: corpus
                .files
                .get_key_value(file)
                .map(|(k, _)| k.as_str())
                .unwrap(),
        },
        reg: Registry::new(),
        items: Vec::new(),
        warnings: Vec::new(),
    };
    if let Some(schemas) = schemas_of(&f.doc) {
        for (k, _) in schemas {
            if let Some(k) = k.as_str() {
                cx.reg
                    .alloc(&names.types[&(file.to_string(), k.to_string())]);
            }
        }
        for (k, v) in schemas {
            let Some(k) = k.as_str() else { continue };
            let rust = names.types[&(file.to_string(), k.to_string())].clone();
            let mut kind = cx.kind_for(&rust, v);
            // `XxxRm` primitives are written as `type: string, nullable: true` (objects/enums use
            // `anyOf [T, NullValue]`, handled by `Shape::Rm`): keep absent/null/value distinguishable.
            if v.get("nullable").and_then(Value::as_bool) == Some(true)
                && let Kind::Alias(t) = &mut kind
                && !matches!(t, Ty::Nullable(_) | Ty::Prim(Prim::Json | Prim::Unit))
            {
                *t = Ty::Nullable(Box::new(t.clone()));
            }
            cx.items.push(Item {
                name: rust,
                schema: Some(k.to_string()),
                doc: description(v),
                kind,
            });
        }
    }
    let (service, ops, callbacks) = cx.lower_service(&f.doc, &info.ident);
    let info_s = |key: &str| {
        f.doc
            .get("info")
            .and_then(|i| i.get(key))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
    };
    Lowered {
        warnings: cx
            .warnings
            .into_iter()
            .map(|w| format!("{file}: {w}"))
            .collect(),
        module: Module {
            file: file.to_string(),
            ident: info.ident.clone(),
            crate_name: info.crate_name.clone(),
            title: info_s("title"),
            version: info_s("version"),
            description: info_s("description"),
            external_docs: f
                .doc
                .get("externalDocs")
                .and_then(|e| e.get("description"))
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string()),
            items: cx.items,
            service,
            ops,
            callbacks,
        },
    }
}

// ---------------------------------------------------------------------------------------------
// shape classification (read-only; shared by lowering and struct-likeness checks)

#[derive(Clone, Copy)]
pub(crate) struct Resolver<'a> {
    pub(crate) corpus: &'a Corpus,
    pub(crate) names: &'a Names,
    pub(crate) file: &'a str,
}

enum Shape<'a> {
    Ref(&'a str),
    /// `allOf`/`oneOf`/`anyOf` with a single member and nothing else of substance.
    Single(&'a Value),
    AllOf(&'a Vec<Value>),
    /// `anyOf: [T, NullValue]` — payload is `T`.
    Rm(&'a Value),
    /// `anyOf: [string enum, string]` — payload is the enum member.
    Ext(&'a Value),
    /// `anyOf: [string enum, NullValue, string]` — a removable extensible enum (TS 29.512 `AfSigProtocol`,
    /// `MeteringMethod`, `ReportingLevel`); payload is the enum member.
    RmExt(&'a Value),
    Union(&'a Vec<Value>),
    StringEnum(Vec<String>),
    Prim(Prim),
    Array(Option<&'a Value>),
    Object,
    /// Free-form map; `Some` = value schema, `None` = any JSON.
    Map(Option<&'a Value>),
    Json,
}

pub(crate) fn seq<'v>(v: &'v Value, key: &str) -> Option<&'v Vec<Value>> {
    v.get(key)?.as_sequence()
}

fn has_properties(v: &Value) -> bool {
    v.get("properties")
        .and_then(Value::as_mapping)
        .is_some_and(|m| !m.is_empty())
}

pub(crate) fn description(v: &Value) -> Option<String> {
    let d = v.get("description")?.as_str()?.trim();
    (!d.is_empty()).then(|| d.to_string())
}

impl<'a> Resolver<'a> {
    /// Resolves a `$ref` to `(file, schema name)`. Every `$ref` inside schemas targets
    /// `#/components/schemas/<name>` (verified over the whole corpus by `cargo xtask stats`).
    pub(crate) fn parse_ref(&self, raw: &str) -> Option<(&'a str, String)> {
        let t = RefTarget::parse(raw);
        let file = match &t.file {
            None => self.file,
            Some(f) => self.corpus.files.get_key_value(f.as_str())?.0.as_str(),
        };
        let name = percent_decode(&t.pointer)
            .strip_prefix("/components/schemas/")?
            .to_string();
        let name = name.replace("~1", "/").replace("~0", "~");
        (!name.contains('/')).then_some((file, name))
    }

    /// Resolves a `$ref` to `#/components/<section>/<name>` (following chains of refs) and returns the
    /// file that finally defines it together with the value.
    pub(crate) fn component(&self, raw: &str, section: &str) -> Option<(&'a str, &'a Value)> {
        let mut file = self.file;
        let mut raw = raw.to_string();
        for _ in 0..8 {
            let t = RefTarget::parse(&raw);
            let f = match &t.file {
                None => file,
                Some(f) => self.corpus.files.get_key_value(f.as_str())?.0.as_str(),
            };
            let pointer = percent_decode(&t.pointer);
            let name = pointer.strip_prefix(&format!("/components/{section}/"))?;
            let value = self
                .corpus
                .files
                .get(f)?
                .doc
                .get("components")?
                .get(section)?
                .get(name)?;
            match value.get("$ref").and_then(Value::as_str) {
                Some(next) => {
                    file = f;
                    raw = next.to_string();
                }
                None => return Some((f, value)),
            }
        }
        None
    }

    pub(crate) fn schema(&self, file: &str, name: &str) -> Option<&'a Value> {
        schemas_of(&self.corpus.files.get(file)?.doc)?.get(name)
    }

    pub(crate) fn in_file(&self, file: &'a str) -> Resolver<'a> {
        Resolver { file, ..*self }
    }

    /// Every `required` property name of `v`, directly or through `$ref` and `allOf` members.
    fn required_names(&self, v: &'a Value, depth: u8) -> HashSet<String> {
        let mut out = HashSet::new();
        if depth > 16 {
            return out;
        }
        if let Some(r) = v.get("$ref").and_then(Value::as_str) {
            if let Some((f, n)) = self.parse_ref(r)
                && let Some(t) = self.schema(f, &n)
            {
                out.extend(self.in_file(f).required_names(t, depth + 1));
            }
            return out;
        }
        out.extend(
            seq(v, "required")
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(str::to_string)),
        );
        for m in seq(v, "allOf").into_iter().flatten() {
            out.extend(self.required_names(m, depth + 1));
        }
        out
    }

    /// The `type` of `v`, following `$ref`.
    fn json_type(&self, v: &'a Value, depth: u8) -> Option<&'a str> {
        if depth > 16 {
            return None;
        }
        if let Some(r) = v.get("$ref").and_then(Value::as_str) {
            return self
                .parse_ref(r)
                .and_then(|(f, n)| self.schema(f, &n).map(|t| (f, t)))
                .and_then(|(f, t)| self.in_file(f).json_type(t, depth + 1));
        }
        v.get("type").and_then(Value::as_str)
    }

    /// Every property name `v` declares, directly or through `$ref` and `allOf` members.
    fn property_names(&self, v: &'a Value, depth: u8) -> HashSet<String> {
        let mut out = HashSet::new();
        if depth > 16 {
            return out;
        }
        if let Some(r) = v.get("$ref").and_then(Value::as_str) {
            if let Some((f, n)) = self.parse_ref(r)
                && let Some(t) = self.schema(f, &n)
            {
                out.extend(self.in_file(f).property_names(t, depth + 1));
            }
            return out;
        }
        if let Some(props) = v.get("properties").and_then(Value::as_mapping) {
            out.extend(props.keys().filter_map(|k| k.as_str().map(str::to_string)));
        }
        for m in seq(v, "allOf").into_iter().flatten() {
            out.extend(self.property_names(m, depth + 1));
        }
        out
    }

    /// `v` with its `$ref` chain followed, and the file that finally defines it.
    fn deref(&self, v: &'a Value) -> (&'a str, &'a Value) {
        let (mut file, mut cur) = (self.file, v);
        for _ in 0..16 {
            let Some((f, n)) = cur
                .get("$ref")
                .and_then(Value::as_str)
                .and_then(|r| self.in_file(file).parse_ref(r))
            else {
                break;
            };
            let Some(t) = self.schema(f, &n) else { break };
            file = f;
            cur = t;
        }
        (file, cur)
    }

    /// Every property `v` declares with the file that defines it, through `$ref` and `allOf` members.
    fn properties_with_files(
        &self,
        v: &'a Value,
        depth: u8,
        out: &mut Vec<(String, &'a str, &'a Value)>,
    ) {
        if depth > 16 {
            return;
        }
        let (file, v) = self.deref(v);
        if let Some(props) = v.get("properties").and_then(Value::as_mapping) {
            for (k, pv) in props {
                if let Some(k) = k.as_str() {
                    out.push((k.to_string(), file, pv));
                }
            }
        }
        for m in seq(v, "allOf").into_iter().flatten() {
            self.in_file(file).properties_with_files(m, depth + 1, out);
        }
    }

    /// How each property of the schema of an `application/x-www-form-urlencoded` body is written (the
    /// `Kind` variants of `sbi_core::form`): the property's own `encoding` with `contentType: application/json`
    /// is JSON text, an array is repeated pairs, an object (no rule in the specs) is JSON text, every other
    /// property is its text.
    pub(crate) fn form_fields(
        &self,
        schema: &'a Value,
        encoding: Option<&'a Value>,
    ) -> Vec<(String, &'static str)> {
        let mut props = Vec::new();
        self.properties_with_files(schema, 0, &mut props);
        props.sort_by(|a, b| a.0.cmp(&b.0));
        props.dedup_by(|a, b| a.0 == b.0);
        props
            .into_iter()
            .map(|(name, file, pv)| {
                let json_encoded = encoding
                    .and_then(|e| e.get(name.as_str()))
                    .and_then(|e| e.get("contentType"))
                    .and_then(Value::as_str)
                    .is_some_and(|ct| ct.contains("json"));
                let r = self.in_file(file);
                let (dfile, dv) = r.deref(pv);
                let kind = if json_encoded {
                    "Json"
                } else {
                    match r.json_type(pv, 0) {
                        Some("integer") => "Int",
                        Some("number") => "Num",
                        Some("boolean") => "Bool",
                        Some("object") => "Json",
                        Some("array") => {
                            let items = dv.get("items");
                            match items.and_then(|i| self.in_file(dfile).json_type(i, 0)) {
                                Some("integer") => "IntList",
                                Some("number") => "NumList",
                                Some("boolean") => "BoolList",
                                Some("object" | "array") => "Json",
                                _ => "TextList",
                            }
                        }
                        _ => "Text",
                    }
                };
                (name, kind)
            })
            .collect()
    }

    /// `v` is a `$ref` to a schema that is removable (`...Rm`, `nullable: true`) already.
    fn ref_is_removable(&self, v: &Value) -> bool {
        v.get("$ref")
            .and_then(Value::as_str)
            .and_then(|r| self.parse_ref(r))
            .and_then(|(f, n)| self.schema(f, &n).map(|t| (f, t)))
            .is_some_and(|(f, t)| {
                let shape = self.in_file(f).shape(t);
                // an alias of a primitive, array, ... with `nullable: true` becomes `Nullable<..>` (see
                // `lower_file`); a struct or enum with the flag does not, its fields have to carry it
                matches!(shape, Shape::Rm(_) | Shape::RmExt(_))
                    || (t.get("nullable").and_then(Value::as_bool) == Some(true)
                        && !matches!(
                            shape,
                            Shape::Object
                                | Shape::AllOf(_)
                                | Shape::Union(_)
                                | Shape::StringEnum(_)
                        ))
            })
    }

    fn is_null_value_ref(&self, v: &Value) -> bool {
        v.get("$ref")
            .and_then(Value::as_str)
            .is_some_and(|r| r.ends_with("/NullValue"))
    }

    fn is_string_enum(&self, v: &'a Value, depth: u8) -> bool {
        if depth > 16 {
            return false;
        }
        if let Some(r) = v.get("$ref").and_then(Value::as_str) {
            return match self
                .parse_ref(r)
                .and_then(|(f, n)| self.schema(f, &n).map(|s| (f, s)))
            {
                Some((f, s)) => self.in_file(f).is_string_enum(s, depth + 1),
                None => false,
            };
        }
        matches!(self.shape(v), Shape::StringEnum(_))
    }

    fn is_plain_string(v: &Value) -> bool {
        v.get("$ref").is_none()
            && v.get("enum").is_none()
            && v.get("type").and_then(Value::as_str) == Some("string")
            && !matches!(v.get("format").and_then(Value::as_str), Some("binary"))
    }

    fn shape(&self, v: &'a Value) -> Shape<'a> {
        if let Some(r) = v.get("$ref").and_then(Value::as_str) {
            return Shape::Ref(r);
        }
        if let Some(a) = seq(v, "allOf") {
            return match (has_properties(v), a.len()) {
                (false, 1) => Shape::Single(&a[0]),
                (false, _) => match annotated_ref(a) {
                    Some(m) => Shape::Single(m),
                    None => Shape::AllOf(a),
                },
                _ => Shape::AllOf(a),
            };
        }
        for key in ["oneOf", "anyOf"] {
            let Some(a) = seq(v, key) else { continue };
            // `required: [a]` alternatives next to `properties` only constrain which properties must be
            // present ("at least one of"); the schema itself is still an object
            if has_properties(v) && a.iter().all(is_constraint_only) {
                continue;
            }
            if a.len() == 1 {
                return Shape::Single(&a[0]);
            }
            if a.len() == 3
                && let Some(i) = a.iter().position(|e| self.is_null_value_ref(e))
            {
                // the null member next to an extensible enum: removable, and still extensible
                let rest: Vec<&Value> = (0..3).filter(|&j| j != i).map(|j| &a[j]).collect();
                for k in 0..2 {
                    if Self::is_plain_string(rest[k]) && self.is_string_enum(rest[1 - k], 0) {
                        return Shape::RmExt(rest[1 - k]);
                    }
                }
            }
            if a.len() == 2 {
                if let Some(i) = a.iter().position(|e| self.is_null_value_ref(e)) {
                    return Shape::Rm(&a[1 - i]);
                }
                for i in 0..2 {
                    if Self::is_plain_string(&a[i]) && self.is_string_enum(&a[1 - i], 0) {
                        return Shape::Ext(&a[1 - i]);
                    }
                }
            }
            return Shape::Union(a);
        }
        let ty = v.get("type").and_then(Value::as_str);
        if let Some(values) = seq(v, "enum") {
            let as_text = !matches!(ty, Some("boolean" | "integer" | "number"));
            let strings: Vec<String> = values
                .iter()
                .filter_map(|x| scalar_to_string(x, as_text))
                .collect();
            if strings.is_empty() {
                return Shape::Prim(Prim::Unit);
            }
            return match ty {
                Some("boolean") => Shape::Prim(Prim::Bool),
                Some("integer") | Some("number") => Shape::Prim(prim_of(v)),
                _ => Shape::StringEnum(strings),
            };
        }
        if has_properties(v) {
            return Shape::Object;
        }
        match ty {
            Some("object") | None if v.get("additionalProperties").is_some() => {
                match v.get("additionalProperties") {
                    Some(m) if m.is_mapping() => Shape::Map(Some(m)),
                    Some(Value::Bool(true)) => Shape::Map(None),
                    _ => Shape::Json,
                }
            }
            Some("array") => Shape::Array(v.get("items")),
            Some("string" | "integer" | "number" | "boolean") => Shape::Prim(prim_of(v)),
            _ => Shape::Json,
        }
    }

    /// Can this schema be `#[serde(flatten)]`ed into a struct?
    fn struct_like(&self, v: &'a Value, depth: u8) -> bool {
        if depth > 16 {
            return false;
        }
        match self.shape(v) {
            Shape::Object | Shape::AllOf(_) | Shape::Map(_) => true,
            Shape::Single(e) => self.struct_like(e, depth + 1),
            Shape::Ref(r) => match self
                .parse_ref(r)
                .and_then(|(f, n)| self.schema(f, &n).map(|s| (f, s)))
            {
                Some((f, s)) => self.in_file(f).struct_like(s, depth + 1),
                None => false,
            },
            _ => false,
        }
    }
}

/// What walking an `allOf` collects: properties and `required` names of the members that are merged into the
/// struct, and the `$ref` members that stay `#[serde(flatten)]` fields.
#[derive(Default)]
struct AllOfParts {
    /// `$ref` members to merge instead of flatten (they clash with a sibling's properties).
    inline: HashSet<String>,
    /// Merge every `$ref` member met from here on (set while inside a merged member).
    inline_all: bool,
    raws: Vec<RawField>,
    required: HashSet<String>,
    flattened: Vec<(String, Ty)>,
}

/// `allOf: [ {$ref: T}, {readOnly: true, description: …} ]`: a reference with annotations added to it (the
/// 3GPP way to give a property its own description). The schema is `T`; reading the members as a struct
/// would make an empty object of a string or a number.
fn annotated_ref(members: &[Value]) -> Option<&Value> {
    const ANNOTATIONS: [&str; 8] = [
        "description",
        "title",
        "readOnly",
        "writeOnly",
        "nullable",
        "example",
        "deprecated",
        "default",
    ];
    let mut refs = members.iter().filter(|m| m.get("$ref").is_some());
    let target = refs.next()?;
    if refs.next().is_some() {
        return None;
    }
    members
        .iter()
        .filter(|m| m.get("$ref").is_none())
        .all(|m| {
            m.as_mapping().is_some_and(|map| {
                map.keys()
                    .all(|k| k.as_str().is_some_and(|k| ANNOTATIONS.contains(&k)))
            })
        })
        .then_some(target)
}

/// A `oneOf`/`anyOf` member that only restricts (`required`, `not`, possibly nested in `allOf`/`anyOf`/
/// `oneOf`), without describing a shape.
fn is_constraint_only(v: &Value) -> bool {
    let Some(m) = v.as_mapping() else {
        return false;
    };
    !m.is_empty()
        && m.iter().all(|(k, val)| match k.as_str() {
            Some("required" | "not" | "description" | "title") => true,
            Some("allOf" | "anyOf" | "oneOf") => val
                .as_sequence()
                .is_some_and(|s| !s.is_empty() && s.iter().all(is_constraint_only)),
            _ => false,
        })
}

/// An enum member as the string it stands for. With `as_text` (a `type: string` enum) a YAML boolean is an
/// unquoted `TRUE`/`FALSE` that the parser turned into a bool: the spec means the uppercase string (5 enums
/// in Rel-20, e.g. `WlanRtt`, all written uppercase), not `"true"`.
///
/// A double quote inside a string member is a typo of the spec (TS 29.518 `FailureReason` lists
/// `SECURITY_MODE_REJECT"`; no 3GPP enumeration has a quote in a value) and is dropped, so the peer gets the
/// value its own specification names.
fn scalar_to_string(v: &Value, as_text: bool) -> Option<String> {
    match v {
        Value::String(s) if s.contains('"') => Some(s.replace('"', "")),
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) if as_text => Some(b.to_string().to_uppercase()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The Rust integer type for an `integer` schema. `format: int32` selects `i32`, other integers `i64`, but a
/// declared range that does not fit wins over the format: Rel-20 has `Uint32Rm` (`format: int32`, maximum
/// 2^32-1, which `i32` cannot hold) and `Uint64` (maximum 2^64-1, which `i64` cannot hold).
fn integer_prim(v: &Value, format: Option<&str>) -> Prim {
    let min = v.get("minimum").and_then(Value::as_i64);
    let max = v.get("maximum").and_then(Value::as_i64);
    let max_u = v.get("maximum").and_then(Value::as_u64);
    if max_u.is_some_and(|m| m > i64::MAX as u64) && min.is_some_and(|m| m >= 0) {
        return Prim::U64;
    }
    let fits_i32 = max.is_none_or(|m| m <= i64::from(i32::MAX))
        && min.is_none_or(|m| m >= i64::from(i32::MIN));
    if format == Some("int32") && fits_i32 {
        Prim::I32
    } else {
        Prim::I64
    }
}

fn prim_of(v: &Value) -> Prim {
    let format = v.get("format").and_then(Value::as_str);
    match (v.get("type").and_then(Value::as_str), format) {
        (Some("string"), Some("binary")) => Prim::Binary,
        (Some("string"), _) => Prim::String,
        (Some("integer"), fmt) => integer_prim(v, fmt),
        (Some("number"), Some("float")) => Prim::F32,
        (Some("number"), _) => Prim::F64,
        (Some("boolean"), _) => Prim::Bool,
        _ => Prim::Json,
    }
}

// ---------------------------------------------------------------------------------------------
// lowering

pub(crate) struct Cx<'a> {
    pub(crate) res: Resolver<'a>,
    /// Module whose items we are producing; synthesised `TypeId`s belong here even while `res` points
    /// at another file (lowering a `$ref`'d response/parameter).
    pub(crate) home: &'a str,
    pub(crate) reg: Registry,
    /// Names inside `client.rs` (clients, response enums, option structs).
    pub(crate) creg: Registry,
    /// The document's root-level `security` (default for operations without their own).
    pub(crate) root_security: Option<&'a Value>,
    pub(crate) items: Vec<Item>,
    pub(crate) warnings: Vec<String>,
}

/// A property before identifier assignment.
struct RawField {
    json: String,
    ty: Ty,
    nullable: bool,
    doc: Option<String>,
}

impl<'a> Cx<'a> {
    fn id(&self, name: &str) -> TypeId {
        TypeId {
            file: self.home.to_string(),
            name: name.to_string(),
        }
    }

    fn ty_for_ref(&mut self, raw: &str) -> Ty {
        let target = self.res.parse_ref(raw).and_then(|(f, n)| {
            self.res
                .names
                .types
                .get(&(f.to_string(), n))
                .map(|rust| TypeId {
                    file: f.to_string(),
                    name: rust.clone(),
                })
        });
        match target {
            Some(id) => Ty::Named(id),
            None => {
                self.warnings.push(format!(
                    "unresolvable $ref `{raw}` replaced by serde_json::Value"
                ));
                Ty::Prim(Prim::Json)
            }
        }
    }

    /// The `Kind` of the item named `name` that is defined by schema `v`.
    fn kind_for(&mut self, name: &str, v: &'a Value) -> Kind {
        match self.res.shape(v) {
            Shape::Single(e) => self.kind_for(name, e),
            Shape::Object => {
                let (raws, required) = self.properties(name, v);
                let mut fields = Vec::new();
                let mut reg = Registry::new();
                self.push_raws(&mut fields, &mut reg, raws, &required);
                self.additional_properties_field(name, v, &mut fields, &mut reg);
                Kind::Struct(fields)
            }
            Shape::AllOf(members) => {
                let warned = self.warnings.len();
                let fields = self.allof_fields(name, v, members);
                // every member was dropped (not an object, e.g. an array next to a oneOf of objects): an empty
                // struct would accept only `{}` and lose the content, so keep the JSON as it is
                if fields.is_empty() && self.warnings.len() > warned {
                    Kind::Alias(Ty::Prim(Prim::Json))
                } else {
                    Kind::Struct(fields)
                }
            }
            Shape::Union(members) => {
                if has_properties(v) {
                    self.warnings.push(format!(
                        "{name}: `properties` next to oneOf/anyOf with real members are ignored"
                    ));
                }
                Kind::Union(self.union_variants(name, members))
            }
            Shape::StringEnum(values) => {
                let mut reg = Registry::new();
                Kind::StringEnum(
                    values
                        .into_iter()
                        .map(|j| Variant {
                            ident: reg.alloc(&variant(&j)),
                            json: j,
                            ty: None,
                            props: None,
                        })
                        .collect(),
                )
            }
            _ => Kind::Alias(self.lower_ty(name, v)),
        }
    }

    /// A type usable at a use site; anonymous inline objects/enums/unions become new named items.
    pub(crate) fn lower_ty(&mut self, hint: &str, v: &'a Value) -> Ty {
        match self.res.shape(v) {
            Shape::Ref(r) => self.ty_for_ref(r),
            Shape::Prim(p) => Ty::Prim(p),
            Shape::Json => Ty::Prim(Prim::Json),
            Shape::Single(e) => self.lower_ty(hint, e),
            Shape::Array(items) => Ty::Vec(Box::new(match items {
                Some(i) => self.lower_ty(&format!("{hint}Item"), i),
                None => Ty::Prim(Prim::Json),
            })),
            Shape::Map(values) => Ty::Map(Box::new(match values {
                Some(s) => self.lower_ty(&format!("{hint}Value"), s),
                None => Ty::Prim(Prim::Json),
            })),
            Shape::Rm(e) => Ty::Nullable(Box::new(self.lower_ty(hint, e))),
            Shape::Ext(e) => Ty::Ext(Box::new(self.lower_ty(&format!("{hint}Known"), e))),
            Shape::RmExt(e) => Ty::Nullable(Box::new(Ty::Ext(Box::new(
                self.lower_ty(&format!("{hint}Known"), e),
            )))),
            Shape::Object | Shape::AllOf(_) | Shape::Union(_) | Shape::StringEnum(_) => {
                let name = self.reg.alloc(&pascal(hint));
                let kind = self.kind_for(&name, v);
                self.items.push(Item {
                    name: name.clone(),
                    schema: None,
                    doc: description(v),
                    kind,
                });
                Ty::Named(self.id(&name))
            }
        }
    }

    /// The `properties` of `v`, lowered, plus its `required` list.
    fn properties(&mut self, name: &str, v: &'a Value) -> (Vec<RawField>, HashSet<String>) {
        let required: HashSet<String> = seq(v, "required")
            .map(|r| {
                r.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let mut raws = Vec::new();
        if let Some(props) = v.get("properties").and_then(Value::as_mapping) {
            for (k, pv) in props {
                let Some(k) = k.as_str() else { continue };
                let ty = self.lower_ty(&format!("{name}{}", pascal(k)), pv);
                let nullable = pv.get("nullable").and_then(Value::as_bool).unwrap_or(false);
                // An optional property that may be `null` (merge-patch "remove this attribute", mostly the
                // TS 29.122 `...Patch` / `...Rm` objects): as a plain `Option<T>` the null would read as
                // absent. Keep absent, null and value apart, like the `...Rm` types. (The 3GPP specs also put
                // `nullable` next to a `$ref`, e.g. TS 29.512 `payloadHdrReq`, which OpenAPI 3.0 ignores but
                // the authors mean; a target that is removable itself is left alone.)
                let ty = if nullable
                    && !required.contains(k)
                    && !self.res.ref_is_removable(pv)
                    && !matches!(ty, Ty::Nullable(_) | Ty::Prim(Prim::Unit))
                {
                    Ty::Nullable(Box::new(ty))
                } else {
                    ty
                };
                raws.push(RawField {
                    json: k.to_string(),
                    ty,
                    nullable,
                    doc: description(pv),
                });
            }
        }
        (raws, required)
    }

    fn push_raws(
        &mut self,
        fields: &mut Vec<Field>,
        reg: &mut Registry,
        raws: Vec<RawField>,
        required: &HashSet<String>,
    ) {
        for r in raws {
            fields.push(Field {
                ident: reg.alloc(&snake(&r.json)),
                required: required.contains(&r.json),
                json: r.json,
                ty: r.ty,
                nullable: r.nullable,
                flatten: false,
                doc: r.doc,
            });
        }
    }

    /// `additionalProperties` next to declared properties: capture unknown members in a flattened map.
    fn additional_properties_field(
        &mut self,
        name: &str,
        v: &'a Value,
        fields: &mut Vec<Field>,
        reg: &mut Registry,
    ) {
        let value_ty = match v.get("additionalProperties") {
            Some(m) if m.is_mapping() => Some(self.lower_ty(&format!("{name}Value"), m)),
            Some(Value::Bool(true)) => Some(Ty::Prim(Prim::Json)),
            _ => None,
        };
        if let Some(t) = value_ty {
            fields.push(Field {
                json: String::new(),
                ident: reg.alloc("additional_properties"),
                ty: Ty::Map(Box::new(t)),
                required: true,
                nullable: false,
                flatten: true,
                doc: Some("Members not declared by the schema.".into()),
            });
        }
    }

    fn allof_fields(&mut self, name: &str, v: &'a Value, members: &'a [Value]) -> Vec<Field> {
        let mut cx = AllOfParts {
            inline: self.overlapping_refs(v, members),
            ..AllOfParts::default()
        };
        self.collect_allof(name, v, members, &mut cx);
        let AllOfParts {
            raws,
            required,
            flattened,
            ..
        } = cx;

        let mut fields = Vec::new();
        let mut reg = Registry::new();
        for (base, ty) in flattened {
            fields.push(Field {
                json: String::new(),
                ident: reg.alloc(&snake(&base)),
                ty,
                required: true,
                nullable: false,
                flatten: true,
                doc: None,
            });
        }
        // duplicate property names across members: the later definition refines the earlier one, so it
        // replaces it (keeping the earlier position)
        let mut merged: Vec<RawField> = Vec::new();
        for r in raws {
            match merged.iter().position(|m| m.json == r.json) {
                Some(i) => merged[i] = r,
                None => merged.push(r),
            }
        }
        let raws = merged;
        self.push_raws(&mut fields, &mut reg, raws, &required);
        self.additional_properties_field(name, v, &mut fields, &mut reg);
        fields
    }

    /// The `$ref` members of an `allOf` that declare a property another member (or the schema itself)
    /// declares too. Those cannot be flattened and are merged instead.
    fn overlapping_refs(&self, v: &'a Value, members: &'a [Value]) -> HashSet<String> {
        let mut sets: Vec<HashSet<String>> = members
            .iter()
            .map(|m| self.res.property_names(m, 0))
            .collect();
        sets.push(
            v.get("properties")
                .and_then(Value::as_mapping)
                .map(|p| {
                    p.keys()
                        .filter_map(|k| k.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
        );
        let mut out = HashSet::new();
        for (i, m) in members.iter().enumerate() {
            let Some(r) = m.get("$ref").and_then(Value::as_str) else {
                continue;
            };
            let clash = sets
                .iter()
                .enumerate()
                .any(|(j, other)| j != i && !other.is_disjoint(&sets[i]));
            if clash {
                out.insert(r.to_string());
            }
        }
        out
    }

    fn collect_allof(
        &mut self,
        name: &str,
        v: &'a Value,
        members: &'a [Value],
        cx: &mut AllOfParts,
    ) {
        for m in members {
            if let Some(r) = m.get("$ref").and_then(Value::as_str) {
                let target = self
                    .res
                    .parse_ref(r)
                    .and_then(|(f, n)| self.res.schema(f, &n).map(|s| (f, n, s)));
                match target {
                    // The member and a sibling declare the same property. `#[serde(flatten)]` cannot
                    // express that (the key goes to one side only, and is written twice), so the member's
                    // properties are merged into this struct instead.
                    Some((f, _, s))
                        if (cx.inline_all || cx.inline.contains(r))
                            && self.res.in_file(f).struct_like(s, 0) =>
                    {
                        let saved = (self.res, cx.inline_all);
                        self.res = saved.0.in_file(f);
                        cx.inline_all = true;
                        match seq(s, "allOf") {
                            Some(inner) => self.collect_allof(name, s, inner, cx),
                            None => {
                                let (r, req) = self.properties(name, s);
                                cx.raws.extend(r);
                                cx.required.extend(req);
                            }
                        }
                        (self.res, cx.inline_all) = saved;
                    }
                    Some((f, n, s)) if self.res.in_file(f).struct_like(s, 0) => {
                        let ty = self.ty_for_ref(r);
                        cx.flattened.push((n, ty));
                    }
                    _ => self.warnings.push(format!(
                        "{name}: allOf member `{r}` is not an object schema and was dropped"
                    )),
                }
            } else if let Some(inner) = seq(m, "allOf") {
                self.collect_allof(name, m, inner, cx);
            } else {
                // `required`-only alternatives are validation, not shape: dropping them is lossless and
                // silent; real alternatives would be lost, so say so
                let real_alternatives = ["oneOf", "anyOf"]
                    .iter()
                    .filter_map(|k| seq(m, k))
                    .any(|alts| !alts.iter().all(is_constraint_only));
                if real_alternatives {
                    self.warnings.push(format!(
                        "{name}: oneOf/anyOf alternatives inside allOf were dropped"
                    ));
                }
                let (r, req) = self.properties(name, m);
                cx.raws.extend(r);
                cx.required.extend(req);
            }
        }
        let (r, req) = self.properties(name, v);
        cx.raws.extend(r);
        cx.required.extend(req);
    }

    /// The order in which an untagged enum tries the members of a `oneOf`/`anyOf`.
    ///
    /// Spec order, except that a member whose `required` properties are a strict subset of a later
    /// member's goes after it. serde takes the first member that parses and ignores unknown members, so
    /// `{nfType, nfGroupId}` would otherwise be read as the earlier `NfTypeCond {nfType}` and lose
    /// `nfGroupId`. (The specs keep such members apart with `not: required: [...]`, which is not
    /// modelled.) Members with more required properties come first; ties keep the spec order.
    fn union_order(&self, members: &'a [Value]) -> Vec<&'a Value> {
        let req: Vec<HashSet<String>> = members
            .iter()
            .map(|m| self.res.required_names(m, 0))
            .collect();
        let shadowed = (0..members.len()).any(|i| {
            (i + 1..members.len()).any(|j| req[i].len() < req[j].len() && req[i].is_subset(&req[j]))
        });
        let mut order: Vec<usize> = (0..members.len()).collect();
        if shadowed {
            order.sort_by_key(|&i| std::cmp::Reverse(req[i].len()));
        }
        // serde reads a JSON array into a struct too (field by field), so an all-optional object member
        // tried first would swallow an array instance: arrays go first (`ImmediateReport`)
        // a JSON integer also reads as a float, and would come back as `100.0`: integers before floats
        order.sort_by_key(|&i| match self.res.json_type(&members[i], 0) {
            Some("array") => 0,
            Some("integer") => 1,
            Some("number") => 3,
            _ => 2,
        });
        order.into_iter().map(|i| &members[i]).collect()
    }

    fn union_variants(&mut self, name: &str, members: &'a [Value]) -> Vec<Variant> {
        let mut reg = Registry::new();
        let ordered = self.union_order(members);
        // Members that share their required set (often: none) are not told apart by the order they are
        // tried in; the generated `Deserialize` then ranks them by the keys of the instance instead.
        let props: Vec<Vec<String>> = ordered
            .iter()
            .map(|m| {
                let mut p: Vec<String> = self.res.property_names(m, 0).into_iter().collect();
                p.sort();
                p
            })
            .collect();
        let req: Vec<std::collections::BTreeSet<String>> = ordered
            .iter()
            .map(|m| self.res.required_names(m, 0).into_iter().collect())
            .collect();
        let tied = (0..req.len()).any(|i| (i + 1..req.len()).any(|j| req[i] == req[j]));
        // members without properties (an array, a string) simply score nothing for an object
        let rank_by_keys = tied && props.iter().filter(|p| !p.is_empty()).count() >= 2;
        ordered
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                let ty = self.lower_ty(&format!("{name}{}", i + 1), m);
                Variant {
                    ident: reg.alloc(&pascal(&variant_ident(&ty))),
                    json: String::new(),
                    ty: Some(ty),
                    props: rank_by_keys.then(|| props[i].clone()),
                }
            })
            .collect()
    }
}

/// Variant name for an untagged-union member, derived from its type.
fn variant_ident(ty: &Ty) -> String {
    match ty {
        Ty::Named(id) => id.name.trim_start_matches('_').to_string(),
        Ty::Prim(p) => match p {
            Prim::String => "String",
            Prim::I32 | Prim::I64 | Prim::U64 => "Integer",
            Prim::F32 | Prim::F64 => "Number",
            Prim::Bool => "Boolean",
            Prim::Json => "Json",
            Prim::Unit => "Null",
            Prim::Binary => "Binary",
        }
        .to_string(),
        Ty::Vec(t) => format!("{}List", variant_ident(t)),
        Ty::Map(t) => format!("{}Map", variant_ident(t)),
        Ty::Nullable(t) | Ty::Ext(t) | Ty::Boxed(t) => variant_ident(t),
    }
}
