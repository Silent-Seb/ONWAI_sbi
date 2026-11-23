//! Intermediate representation between the OpenAPI documents and emitted Rust.

/// A named Rust type: the module (spec file) it lives in and its identifier there.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId {
    pub file: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prim {
    String,
    I32,
    I64,
    F32,
    F64,
    Bool,
    /// Any JSON value (`serde_json::Value`).
    Json,
    /// JSON `null` (the 3GPP `NullValue`).
    Unit,
    /// `format: binary` (only meaningful in multipart parts); raw bytes.
    Binary,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Prim(Prim),
    Named(TypeId),
    Vec(Box<Ty>),
    /// `HashMap<String, T>`
    Map(Box<Ty>),
    /// 3GPP removable attribute: `sbi_core::Nullable<T>`
    Nullable(Box<Ty>),
    /// 3GPP extensible enum: `sbi_core::ExtEnum<T>`
    Ext(Box<Ty>),
    Boxed(Box<Ty>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// Property name on the wire.
    pub json: String,
    pub ident: String,
    pub ty: Ty,
    pub required: bool,
    /// Schema says `nullable: true`.
    pub nullable: bool,
    /// `#[serde(flatten)]` (allOf members and `additionalProperties` next to properties).
    pub flatten: bool,
    pub doc: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    pub ident: String,
    /// Wire value (string enums) — unused for unions.
    pub json: String,
    /// Payload (unions) — `None` for string enums.
    pub ty: Option<Ty>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Struct(Vec<Field>),
    StringEnum(Vec<Variant>),
    /// `oneOf` / `anyOf` rendered as an untagged enum.
    Union(Vec<Variant>),
    Alias(Ty),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub name: String,
    /// Original schema name, when the item comes from `components/schemas` (synthesised items: `None`).
    pub schema: Option<String>,
    pub doc: Option<String>,
    pub kind: Kind,
}

/// All generated items of one spec file.
#[derive(Debug, Clone)]
pub struct Module {
    pub file: String,
    pub ident: String,
    pub crate_name: String,
    pub title: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub external_docs: Option<String>,
    pub items: Vec<Item>,
}

impl Ty {
    /// Named types contained *by value* (not behind `Vec`, `HashMap` or `Box`): these determine whether
    /// a type has infinite size.
    pub fn by_value_refs<'a>(&'a self, out: &mut Vec<&'a TypeId>) {
        match self {
            Ty::Named(id) => out.push(id),
            Ty::Nullable(t) | Ty::Ext(t) => t.by_value_refs(out),
            Ty::Prim(_) | Ty::Vec(_) | Ty::Map(_) | Ty::Boxed(_) => {}
        }
    }
}
