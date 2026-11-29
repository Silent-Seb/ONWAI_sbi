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
    /// An unsigned 64-bit range (`maximum` above `i64::MAX`, e.g. `Uint64`).
    U64,
    F32,
    F64,
    Bool,
    /// Any JSON value (`serde_json::Value`).
    Json,
    /// JSON `null` (the 3GPP `NullValue`).
    Unit,
    /// `format: binary` inside a JSON schema: kept as text (octets cannot appear in JSON as such).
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
    /// Property names the member declares, set on every variant of a union whose members share their
    /// required set (see `sbi_core::union_support`); `None` otherwise.
    pub props: Option<Vec<String>>,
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

/// What a media type means to the generated client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MediaClass {
    /// `application/json` and other `+json` types (including `3gppHal+json`).
    Json,
    JsonPatch,
    MergePatch,
    /// `application/problem+json`
    Problem,
    /// `multipart/related`
    Multipart,
    /// `application/x-www-form-urlencoded` with a schema: `Body::form` says how each property is written.
    Form,
    /// everything else (`octet-stream`, `x-pem-file`, `*/*`, …): raw bytes.
    Binary,
}

/// One media type of a request or response body.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub class: MediaClass,
    /// The media type as written in the spec (first one seen for this class).
    pub content_type: String,
    /// Payload type for `Json`/`JsonPatch`/`MergePatch`/`Problem`; `None` for raw bytes and multipart.
    pub ty: Option<Ty>,
    /// For `Form`: each property of the schema with the `sbi_core::form::Kind` variant it is written as.
    pub form: Vec<(String, &'static str)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamIn {
    Path,
    Query,
    Header,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// Name on the wire.
    pub name: String,
    pub ident: String,
    pub location: ParamIn,
    pub ty: Ty,
    pub required: bool,
    /// Array parameter rendered as repeated `name=a&name=b` (OpenAPI `form` + `explode: true`, the default).
    pub explode: bool,
    /// Declared with `content: application/json` instead of `schema`.
    pub as_json: bool,
    pub doc: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RequestBody {
    pub required: bool,
    pub bodies: Vec<Body>,
    /// Name of the generated enum when more than one body class is possible.
    pub enum_ident: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResponseVariant {
    pub status: u16,
    /// e.g. `Ok200`
    pub ident: String,
    pub bodies: Vec<Body>,
    /// Name of the generated enum when more than one body class is possible.
    pub enum_ident: Option<String>,
    /// Response header names declared by the spec (documentation only).
    pub headers: Vec<String>,
    pub doc: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Operation {
    /// Method name on the client (`snake_case` of `operationId`).
    pub name: String,
    pub operation_id: Option<String>,
    /// Upper-case HTTP method.
    pub method: String,
    pub path: String,
    pub doc: Option<String>,
    /// Path params in template order, then query, then header params.
    pub params: Vec<Param>,
    pub request: Option<RequestBody>,
    /// Typed (non-collapsed) response statuses, ascending.
    pub responses: Vec<ResponseVariant>,
    /// `ProblemDetails` type used to decode every other error status, when the spec names one.
    pub problem_ty: Option<Ty>,
    /// `<Op>Response`
    pub response_ident: String,
    /// `<Op>Options` (only used when there are optional query/header params)
    pub options_ident: String,
    /// Accepted OAuth2 scope sets (any one suffices); alternatives without scopes are omitted.
    pub security: Vec<Vec<String>>,
}

/// Service-level facts of one spec file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Service {
    /// Path prefix after `{apiRoot}`, e.g. `/namf-comm/v1` (no trailing slash; may be empty).
    pub base_path: String,
    /// First OAuth2 scope of the root `security` requirement, e.g. `namf-comm`.
    pub scope: Option<String>,
    /// `<Module>Client`
    pub client_ident: String,
}

/// A notification the *producer* sends to a URI the consumer supplied (`callbacks:` of an operation).
#[derive(Debug, Clone, PartialEq)]
pub struct CallbackOp {
    /// Key under `callbacks:` (e.g. `onNfStatusNotify`).
    pub name: String,
    /// Runtime expression naming where the URI comes from, e.g. `{$request.body#/nfStatusNotificationUri}`.
    pub expression: String,
    pub op: Operation,
}

impl CallbackOp {
    /// The fixed path the spec appends to the URI taken from the request: `/update` for
    /// `{$request.body#/notificationUri}/update`. `None` when the expression is the URI itself, or when
    /// anything after the expression is not a plain path.
    pub fn path_suffix(&self) -> Option<&str> {
        let rest = self.expression.strip_prefix('{')?;
        let suffix = &rest[rest.find('}')? + 1..];
        (suffix.starts_with('/') && suffix.len() > 1 && !suffix.contains(['{', '}', '?', '#']))
            .then_some(suffix)
    }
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
    pub service: Service,
    pub ops: Vec<Operation>,
    pub callbacks: Vec<CallbackOp>,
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

impl Module {
    /// Every operation that needs types in `ops.rs`: service operations, then callback operations.
    pub fn all_ops(&self) -> impl Iterator<Item = &Operation> {
        self.ops.iter().chain(self.callbacks.iter().map(|c| &c.op))
    }
    /// Does the module generate any client/server code?
    pub fn has_ops(&self) -> bool {
        !self.ops.is_empty() || !self.callbacks.is_empty()
    }
}
