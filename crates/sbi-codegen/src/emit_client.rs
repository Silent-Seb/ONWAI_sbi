//! IR → `client.rs`: a typed async client per service (one method per operation).
//!
//! Shape of the generated API (see `docs/mapping-rules.md` for the rules):
//!
//! ```text
//! let client = NnrfNfManagementClient::new(transport, "https://nrf.example.com");
//! match client.get_nf_instance("uuid", &GetNfInstanceOptions::default()).await? {
//!     GetNfInstanceResponse::Ok200(reply) => reply.body,   // typed NFProfile
//!     GetNfInstanceResponse::Problem(p)   => …,            // any other 4xx/5xx
//!     GetNfInstanceResponse::Other(raw)   => …,            // undeclared status
//! }
//! ```
//!
//! Every path is fully qualified (`::sbi_core::…`) so that a schema named like a runtime type cannot
//! shadow it.

use std::fmt::Write as _;

use anyhow::{Context, Result};

use crate::emit::{self, EmitCtx};
use crate::ir::{Body, MediaClass, Module, Operation, Param, ParamIn, Prim, Ty};

const CORE: &str = "::sbi_core";

fn class_variant(c: MediaClass) -> &'static str {
    match c {
        MediaClass::Json => "Json",
        MediaClass::JsonPatch => "JsonPatch",
        MediaClass::MergePatch => "MergePatch",
        MediaClass::Problem => "Problem",
        MediaClass::Multipart => "Multipart",
        MediaClass::Form => "Form",
        MediaClass::Binary => "Binary",
    }
}

use crate::emit::doc;

impl EmitCtx<'_> {
    /// `String`, or an alias chain ending in it: such parameters are taken as `&str`.
    fn is_string_like(&self, ty: &Ty) -> bool {
        let mut cur = ty;
        for _ in 0..32 {
            match cur {
                Ty::Prim(Prim::String) => return true,
                Ty::Named(id) => match self.aliases.get(id) {
                    Some(t) => cur = t,
                    None => return false,
                },
                _ => return false,
            }
        }
        false
    }

    /// Type of a by-reference argument.
    fn arg_ty(&self, ty: &Ty) -> String {
        match ty {
            Ty::Vec(inner) => format!("&[{}]", self.ty(inner)),
            t if self.is_string_like(t) => "&str".to_string(),
            t => format!("&{}", self.ty(t)),
        }
    }

    fn body_ty(&self, b: &Body) -> String {
        match (&b.class, &b.ty) {
            (MediaClass::Multipart, _) => format!("{CORE}::multipart_related::MultipartRelated"),
            (MediaClass::Binary, _) => "::std::vec::Vec<u8>".to_string(),
            (_, Some(t)) => self.ty(t),
            (_, None) => "::serde_json::Value".to_string(),
        }
    }
}

/// Emits `enum <name> { Json(T), … }` for a body with several media types.
fn body_enum(out: &mut String, ctx: &EmitCtx, name: &str, bodies: &[Body]) {
    let _ = writeln!(out, "#[derive(Debug, Clone)]\npub enum {name} {{");
    for b in bodies {
        let _ = writeln!(out, "    {}({}),", class_variant(b.class), ctx.body_ty(b));
    }
    let _ = writeln!(out, "}}\n");
}

/// `related`, `mixed` or `parallel`: the subtype of a `multipart/*` media type.
pub(crate) fn multipart_subtype(content_type: &str) -> &'static str {
    let e = content_type.to_ascii_lowercase();
    if e.starts_with("multipart/mixed") {
        "mixed"
    } else if e.starts_with("multipart/parallel") {
        "parallel"
    } else {
        "related"
    }
}

/// Statements that attach `expr` (a reference to the body value) to `req`.
fn apply_body(b: &Body, expr: &str) -> String {
    match b.class {
        MediaClass::Multipart => match multipart_subtype(&b.content_type) {
            "related" => format!("req = req.multipart_related({expr})?;"),
            sub => format!("req = req.multipart_as({sub:?}, {expr})?;"),
        },
        MediaClass::Binary => {
            format!("req = req.body({:?}, ({expr}).to_vec())?;", b.content_type)
        }
        MediaClass::Form => format!("req = req.form({expr}, {})?;", form_fields(b)),
        _ => format!("req = req.json_as({:?}, {expr})?;", b.content_type),
    }
}

/// The `&[sbi_core::form::Field]` expression describing how the properties of a form are written.
pub(crate) fn form_fields(b: &Body) -> String {
    let items: Vec<String> = b
        .form
        .iter()
        .map(|(name, kind)| format!("({name:?}, {CORE}::form::Kind::{kind})"))
        .collect();
    format!("&[{}]", items.join(", "))
}

fn request_param(ctx: &EmitCtx, op: &Operation) -> Option<String> {
    let rb = op.request.as_ref()?;
    let ty = match (&rb.enum_ident, rb.bodies.first()) {
        (Some(e), _) => format!("&{e}"),
        (None, Some(b)) => match b.class {
            MediaClass::Binary => "&[u8]".to_string(),
            _ => format!("&{}", ctx.body_ty(b)),
        },
        (None, None) => return None,
    };
    Some(if rb.required {
        format!("body: {ty}")
    } else {
        format!("body: ::std::option::Option<{ty}>")
    })
}

fn param_value(ctx: &EmitCtx, p: &Param, expr: &str) -> String {
    let list = ctx.is_list(&p.ty);
    match p.location {
        ParamIn::Path => unreachable!("path parameters are expanded separately"),
        ParamIn::Query if p.as_json => format!("query.push_json({:?}, {expr})?;", p.name),
        ParamIn::Query if list && p.explode => {
            format!("query.push_values_exploded({:?}, {expr})?;", p.name)
        }
        ParamIn::Query if list => {
            format!("query.push_values_csv({:?}, {expr})?;", p.name)
        }
        ParamIn::Query => format!("query.push_value({:?}, {expr})?;", p.name),
        ParamIn::Header => format!("req = req.header_named({:?}, {expr})?;", p.name),
    }
}

/// The scope a client asks its `TokenProvider` for: the module's `SCOPE`, unless the operation's own
/// `security` does not accept it (TS 26 services list only per-operation scopes such as
/// `content-hosting-configuration_create`), in which case the first scope of its first alternative.
fn scope_expr(op: &Operation, module_scope: &str) -> String {
    let accepted = op.security.is_empty()
        || op
            .security
            .iter()
            .any(|set| set.iter().any(|s| s == module_scope));
    match op.security.first().and_then(|set| set.first()) {
        Some(own) if !accepted => format!("{own:?}"),
        _ => "super::SCOPE".to_string(),
    }
}

/// `callback`: a notification sent to a consumer-supplied URI (first argument) instead of a service path.
/// `suffix` is the fixed path the spec appends to that URI (`/update`), added by the generated method.
fn operation(
    out: &mut String,
    ctx: &EmitCtx,
    op: &Operation,
    callback: bool,
    suffix: Option<&str>,
    module_scope: &str,
) {
    // ---- signature
    let required: Vec<&Param> = op.params.iter().filter(|p| p.required).collect();
    let optional: Vec<&Param> = op.params.iter().filter(|p| !p.required).collect();
    let mut args: Vec<String> = Vec::new();
    if callback {
        args.push("callback_uri: &str".to_string());
    }
    for p in &required {
        args.push(format!("{}: {}", p.ident, ctx.arg_ty(&p.ty)));
    }
    if let Some(b) = request_param(ctx, op) {
        args.push(b);
    }
    if !optional.is_empty() {
        args.push(format!("options: &{}", op.options_ident));
    }

    let mut text = op.doc.clone().unwrap_or_default();
    if !text.is_empty() {
        text.push_str("\n\n");
    }
    text.push_str(&format!("`{} {}`", op.method, op.path));
    if let Some(id) = &op.operation_id {
        text.push_str(&format!(" (operationId `{id}`)"));
    }
    doc(out, "    ", Some(&text));
    let _ = writeln!(
        out,
        "    pub async fn {}(&self{}{}) -> {CORE}::Result<{}> {{",
        op.name,
        if args.is_empty() { "" } else { ", " },
        args.join(", "),
        op.response_ident
    );

    // ---- path
    let path_params: Vec<&Param> = op
        .params
        .iter()
        .filter(|p| p.location == ParamIn::Path)
        .collect();
    for p in &path_params {
        let _ = writeln!(
            out,
            "        let p_{} = {CORE}::uri::{}({})?;",
            p.ident,
            if ctx.is_list(&p.ty) {
                "list_to_string"
            } else {
                "value_to_string"
            },
            p.ident
        );
    }
    let pairs: Vec<String> = path_params
        .iter()
        .map(|p| format!("({:?}, p_{}.as_str())", p.name, p.ident))
        .collect();
    if !callback {
        let _ = writeln!(
            out,
            "        let path = {CORE}::uri::expand_path({:?}, &[{}])?;",
            op.path,
            pairs.join(", ")
        );
    }

    // ---- query
    let has_query = op.params.iter().any(|p| p.location == ParamIn::Query);
    if has_query {
        let _ = writeln!(out, "        let mut query = {CORE}::uri::Query::new();");
        for p in op.params.iter().filter(|p| p.location == ParamIn::Query) {
            if p.required {
                let _ = writeln!(out, "        {}", param_value(ctx, p, &p.ident));
            } else {
                let _ = writeln!(
                    out,
                    "        if let ::std::option::Option::Some(v) = &options.{} {{ {} }}",
                    p.ident,
                    param_value(ctx, p, "v")
                );
            }
        }
    }
    let url = if let (true, Some(suffix)) = (callback, suffix) {
        format!("{CORE}::uri::callback_url(callback_uri, {suffix:?})")
    } else if callback {
        "callback_uri.to_string()".to_string()
    } else {
        "self.inner.url(super::BASE_PATH, &path)".to_string()
    };
    let _ = writeln!(
        out,
        "        let mut req = {CORE}::client::Request::new({CORE}::http::Method::{}, {url}){};",
        op.method,
        if has_query { ".query(&query)" } else { "" }
    );

    // ---- headers
    for p in op.params.iter().filter(|p| p.location == ParamIn::Header) {
        if p.required {
            let _ = writeln!(out, "        {}", param_value(ctx, p, &p.ident));
        } else {
            let _ = writeln!(
                out,
                "        if let ::std::option::Option::Some(v) = &options.{} {{ {} }}",
                p.ident,
                param_value(ctx, p, "v")
            );
        }
    }

    // ---- body
    if let Some(rb) = &op.request {
        let wrap = |inner: String| {
            if rb.required {
                inner
            } else {
                format!("if let ::std::option::Option::Some(body) = body {{ {inner} }}")
            }
        };
        match (&rb.enum_ident, rb.bodies.first()) {
            (Some(e), _) => {
                let arms: Vec<String> = rb
                    .bodies
                    .iter()
                    .map(|b| {
                        format!(
                            "{e}::{}(v) => {{ {} }}",
                            class_variant(b.class),
                            apply_body(b, "v")
                        )
                    })
                    .collect();
                let _ = writeln!(
                    out,
                    "        {}",
                    wrap(format!("match body {{ {} }}", arms.join(" ")))
                );
            }
            (None, Some(b)) => {
                let _ = writeln!(out, "        {}", wrap(apply_body(b, "body")));
            }
            (None, None) => {}
        }
    }

    let _ = writeln!(
        out,
        "        let resp = self.inner.execute(req, {}).await?;",
        if callback {
            "\"\"".to_string()
        } else {
            scope_expr(op, module_scope)
        }
    );
    let _ = writeln!(
        out,
        "        {}::from_response(resp)\n    }}\n",
        op.response_ident
    );
}

/// Expression decoding the body of `resp` into the type of `bodies`.
fn decode_body(enum_ident: &Option<String>, bodies: &[Body], status: u16) -> String {
    match (enum_ident, bodies) {
        (_, []) => "()".to_string(),
        (None, [b]) => decode_one(b.class, status),
        (Some(e), bodies) => {
            let mut arms = Vec::new();
            if bodies.iter().any(|b| b.class == MediaClass::Problem) {
                arms.push(format!(
                    "::std::option::Option::Some(\"application/problem+json\") => {e}::Problem({})",
                    decode_one(MediaClass::Problem, status)
                ));
            }
            if bodies.iter().any(|b| b.class == MediaClass::Multipart) {
                arms.push(format!(
                    "::std::option::Option::Some(\"multipart/related\" | \"multipart/mixed\" | \"multipart/parallel\") => {e}::Multipart({})",
                    decode_one(MediaClass::Multipart, status)
                ));
            }
            let fallback = bodies
                .iter()
                .find(|b| !matches!(b.class, MediaClass::Problem | MediaClass::Multipart))
                .or_else(|| bodies.first())
                .expect("non-empty");
            arms.push(format!(
                "_ => {e}::{}({})",
                class_variant(fallback.class),
                decode_one(fallback.class, status)
            ));
            format!(
                "match resp.media_type().as_deref() {{ {} }}",
                arms.join(", ")
            )
        }
        (None, _) => unreachable!("several bodies always get an enum"),
    }
}

/// A redirect (3xx) carries its target in `Location`; its body (`RedirectResponse`: cause, targetScp, …)
/// is optional on the wire, so an empty one reads as `{}` instead of failing the whole call.
fn decode_one(class: MediaClass, status: u16) -> String {
    match class {
        MediaClass::Multipart => "resp.multipart_related()?".into(),
        MediaClass::Binary => "resp.body.to_vec()".into(),
        _ if (300..400).contains(&status) => "resp.json_or_empty()?".into(),
        _ => "resp.json()?".into(),
    }
}

fn responses(out: &mut String, ctx: &EmitCtx, op: &Operation) {
    for v in &op.responses {
        if let Some(e) = &v.enum_ident {
            body_enum(out, ctx, e, &v.bodies);
        }
    }
    let problem = op
        .problem_ty
        .as_ref()
        .map_or_else(|| "::serde_json::Value".to_string(), |t| ctx.ty(t));
    let _ = writeln!(out, "/// Result of the `{}` operation.", op.name);
    let _ = writeln!(
        out,
        "#[derive(Debug, Clone)]\npub enum {} {{",
        op.response_ident
    );
    for v in &op.responses {
        let body = match (&v.enum_ident, v.bodies.as_slice()) {
            (_, []) => "()".to_string(),
            (None, [b]) => ctx.body_ty(b),
            (Some(e), _) => e.clone(),
            (None, _) => unreachable!(),
        };
        let mut d = v.doc.clone().unwrap_or_default();
        if !v.headers.is_empty() {
            if !d.is_empty() {
                d.push_str("\n\n");
            }
            d.push_str(&format!(
                "Declared response headers: {}.",
                v.headers.join(", ")
            ));
        }
        doc(out, "    ", (!d.is_empty()).then_some(d.as_str()));
        let _ = writeln!(out, "    {}({CORE}::client::Reply<{body}>),", v.ident);
    }
    let _ = writeln!(
        out,
        "    /// Any other error status (4xx/5xx) with the decoded problem details, if the server sent some."
    );
    let _ = writeln!(out, "    Problem({CORE}::client::ProblemReply<{problem}>),");
    let _ = writeln!(
        out,
        "    /// A status this operation does not declare.\n    Other({CORE}::client::Response),\n}}\n"
    );

    let _ = writeln!(
        out,
        "impl {} {{\n    /// Interprets a received HTTP response (client side).\n    #[allow(clippy::redundant_closure_call)]\n    pub fn from_response(resp: {CORE}::client::Response) -> {CORE}::Result<Self> {{",
        op.response_ident
    );
    let _ = writeln!(out, "        match resp.status.as_u16() {{");
    for v in &op.responses {
        let decode = decode_body(&v.enum_ident, &v.bodies, v.status);
        if v.status >= 300 && !v.bodies.is_empty() {
            // a redirect or error answer whose body is empty or not what the spec says is still an answer: the
            // status and headers (`Location`) reach the caller as `Other` instead of a decode error hiding them
            let _ = writeln!(
                out,
                "            {} => {{ let decoded: {CORE}::Result<_> = (|| ::std::result::Result::Ok({decode}))(); match decoded {{ ::std::result::Result::Ok(body) => ::std::result::Result::Ok(Self::{}({CORE}::client::Reply {{ headers: resp.headers.clone(), body }})), ::std::result::Result::Err(_) => ::std::result::Result::Ok(Self::Other(resp)) }} }}",
                v.status, v.ident
            );
        } else {
            let _ = writeln!(
                out,
                "            {} => {{ let headers = resp.headers.clone(); let body = {decode}; ::std::result::Result::Ok(Self::{}({CORE}::client::Reply {{ headers, body }})) }}",
                v.status, v.ident
            );
        }
    }
    let _ = writeln!(
        out,
        "            s if s >= 400 => ::std::result::Result::Ok(Self::Problem(resp.problem())),"
    );
    let _ = writeln!(
        out,
        "            _ => ::std::result::Result::Ok(Self::Other(resp)),\n        }}\n    }}\n}}\n"
    );

    // provider side: turn a handler's answer into the reply to send
    let _ = writeln!(
        out,
        "impl {} {{\n    /// Converts a handler's answer into the HTTP reply to send (server side).\n    pub fn into_outgoing(self) -> {CORE}::serve::Outgoing {{\n        match self {{",
        op.response_ident
    );
    for v in &op.responses {
        let _ = writeln!(
            out,
            "            Self::{}(r) => {},",
            v.ident,
            encode_body(v.status, &v.enum_ident, &v.bodies)
        );
    }
    let _ = writeln!(
        out,
        "            Self::Problem(p) => {CORE}::serve::problem_outgoing(p),\n            Self::Other(r) => r,\n        }}\n    }}\n}}\n"
    );
}

/// Expression turning `r: Reply<body>` into an `Outgoing` with status `status`.
fn encode_body(status: u16, enum_ident: &Option<String>, bodies: &[Body]) -> String {
    let one = |class: MediaClass, ct: &str, body: &str| match class {
        MediaClass::Multipart => match multipart_subtype(ct) {
            "related" => format!("{CORE}::serve::multipart_reply({status}, r.headers, &{body})"),
            sub => {
                format!("{CORE}::serve::multipart_reply_as({sub:?}, {status}, r.headers, &{body})")
            }
        },
        MediaClass::Binary => {
            format!("{CORE}::serve::bytes_reply({status}, r.headers, {ct:?}, {body})")
        }
        _ => format!("{CORE}::serve::json_reply({status}, r.headers, {ct:?}, &{body})"),
    };
    match (enum_ident, bodies) {
        (_, []) => format!("{CORE}::serve::empty_reply({status}, r.headers)"),
        (None, [b]) => one(b.class, &b.content_type, "r.body"),
        (Some(e), bodies) => {
            let arms: Vec<String> = bodies
                .iter()
                .map(|b| {
                    format!(
                        "{e}::{}(b) => {}",
                        class_variant(b.class),
                        one(b.class, &b.content_type, "b")
                    )
                })
                .collect();
            format!("match r.body {{ {} }}", arms.join(", "))
        }
        (None, _) => unreachable!("several bodies always get an enum"),
    }
}

fn options(out: &mut String, ctx: &EmitCtx, op: &Operation) {
    let optional: Vec<&Param> = op.params.iter().filter(|p| !p.required).collect();
    if optional.is_empty() {
        return;
    }
    let _ = writeln!(
        out,
        "/// Optional query and header parameters of the `{}` operation.",
        op.name
    );
    let _ = writeln!(
        out,
        "#[derive(Debug, Clone, Default)]\npub struct {} {{",
        op.options_ident
    );
    for p in optional {
        doc(out, "    ", p.doc.as_deref());
        let _ = writeln!(
            out,
            "    pub {}: ::std::option::Option<{}>,",
            p.ident,
            ctx.ty(&p.ty)
        );
    }
    let _ = writeln!(out, "}}\n");
}

/// Source of `<module>/client.rs` (syntax-checked; formatting is done on the final files).
pub fn client_rs(m: &Module, ctx: &EmitCtx, commit: &str) -> Result<String> {
    let c = &m.service.client_ident;
    let scope = m.service.scope.as_deref().unwrap_or("");
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Typed client for `{}` (module `{}`).",
        m.file, m.ident
    );
    let _ = writeln!(
        out,
        "//!\n//! @generated by sbi-codegen from `{}` (3GPP 5G_APIs commit `{commit}`). DO NOT EDIT.\n",
        m.file
    );

    let _ = writeln!(out, "use super::ops::*;\n");

    let _ = writeln!(
        out,
        "/// Client for the `{}` service.",
        m.title.as_deref().unwrap_or(&m.ident)
    );
    let _ = writeln!(
        out,
        "#[derive(Debug, Clone)]\npub struct {c}<T, A = {CORE}::auth::NoAuth> {{\n    inner: {CORE}::client::SbiClient<T, A>,\n}}\n"
    );
    let _ = writeln!(
        out,
        "impl<T: {CORE}::client::Transport> {c}<T> {{\n    /// `api_root` is the scheme and authority of the producer NF, e.g. `https://amf.example.com:8080`.\n    pub fn new(transport: T, api_root: impl ::std::convert::Into<::std::string::String>) -> Self {{\n        Self {{ inner: {CORE}::client::SbiClient::new(transport, api_root) }}\n    }}\n}}\n"
    );
    let _ = writeln!(
        out,
        "impl<T: {CORE}::client::Transport, A: {CORE}::auth::TokenProvider> {c}<T, A> {{\n    /// Adds an OAuth2 token provider (called with the service's scope before every request).\n    pub fn with_auth<B: {CORE}::auth::TokenProvider>(self, auth: B) -> {c}<T, B> {{\n        {c} {{ inner: self.inner.with_auth(auth) }}\n    }}\n"
    );
    if m.service.base_path.contains('{') {
        let _ = writeln!(
            out,
            "    /// Sets a server variable of the base path (`{{MnSVersion}}` in [`BASE_PATH`](super::BASE_PATH)): the\n    /// spec gives no usable default, and a request is refused while one is missing.\n    #[must_use]\n    pub fn with_variable(mut self, name: &str, value: impl ::std::convert::Into<::std::string::String>) -> Self {{\n        self.inner = self.inner.with_variable(name, value);\n        self\n    }}\n"
        );
    }
    for op in &m.ops {
        operation(&mut out, ctx, op, false, None, scope);
    }
    let _ = writeln!(out, "}}");

    if !m.callbacks.is_empty() {
        let n = crate::emit_server::notifier_ident(c);
        let _ = writeln!(
            out,
            "\n/// Sends the notifications (callbacks) of this service to the URIs consumers supplied.\n#[derive(Debug, Clone)]\npub struct {n}<T, A = {CORE}::auth::NoAuth> {{\n    inner: {CORE}::client::SbiClient<T, A>,\n}}\n"
        );
        let _ = writeln!(
            out,
            "impl<T: {CORE}::client::Transport> {n}<T> {{\n    pub fn new(transport: T) -> Self {{\n        Self {{ inner: {CORE}::client::SbiClient::new(transport, \"\") }}\n    }}\n}}\n"
        );
        let _ = writeln!(
            out,
            "impl<T: {CORE}::client::Transport, A: {CORE}::auth::TokenProvider> {n}<T, A> {{\n    /// Adds an OAuth2 token provider (called with an empty scope before every notification).\n    pub fn with_auth<B: {CORE}::auth::TokenProvider>(self, auth: B) -> {n}<T, B> {{\n        {n} {{ inner: self.inner.with_auth(auth) }}\n    }}\n"
        );
        for cb in &m.callbacks {
            let mut op = cb.op.clone();
            // document where the URI comes from
            op.doc = Some(format!(
                "Callback `{}`: the URI is taken from `{}`.{}{}",
                cb.name,
                cb.expression,
                cb.path_suffix().map_or_else(String::new, |s| format!(
                    "\n\n`callback_uri` is the value of that field; `{s}` is appended to it."
                )),
                op.doc
                    .as_deref()
                    .map(|d| format!("\n\n{d}"))
                    .unwrap_or_default()
            ));
            operation(&mut out, ctx, &op, true, cb.path_suffix(), scope);
        }
        let _ = writeln!(out, "}}");
    }

    emit::validate(&out).with_context(|| format!("emitting client for {}", m.file))?;
    Ok(out)
}

/// Source of `<module>/ops.rs`: the types shared by client and server (options structs, body enums and
/// response enums).
pub fn ops_rs(m: &Module, ctx: &EmitCtx, commit: &str) -> Result<String> {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Operation types of `{}` (module `{}`): shared by the client and the server.",
        m.file, m.ident
    );
    let _ = writeln!(
        out,
        "//!\n//! @generated by sbi-codegen from `{}` (3GPP 5G_APIs commit `{commit}`). DO NOT EDIT.\n",
        m.file
    );
    for op in m.all_ops() {
        if let Some((e, r)) = op
            .request
            .as_ref()
            .and_then(|r| r.enum_ident.as_ref().map(|e| (e, r)))
        {
            body_enum(&mut out, ctx, e, &r.bodies);
        }
        options(&mut out, ctx, op);
        responses(&mut out, ctx, op);
    }
    emit::validate(&out).with_context(|| format!("emitting operation types for {}", m.file))?;
    Ok(out)
}

#[cfg(test)]
mod scope_tests {
    use super::*;

    fn op(security: &[&[&str]]) -> Operation {
        Operation {
            security: security
                .iter()
                .map(|set| set.iter().map(|s| s.to_string()).collect())
                .collect(),
            ..Operation::default()
        }
    }

    #[test]
    fn an_operation_asks_for_the_module_scope_unless_its_own_security_excludes_it() {
        // TS 29.503: the service-wide scope is one of the accepted alternatives
        let sdm = op(&[&["nudm-sdm"], &["nudm-sdm", "nudm-sdm:nssai:read"]]);
        assert_eq!(scope_expr(&sdm, "nudm-sdm"), "super::SCOPE");
        // no security of its own, or no module scope to compare with
        assert_eq!(scope_expr(&op(&[]), "x"), "super::SCOPE");
        // TS 26.510: every operation lists only its own scope; the module constant is the first operation's
        let create = op(&[&["content-hosting-configuration_create"]]);
        assert_eq!(
            scope_expr(&create, "content-hosting-configuration_enumerate"),
            "\"content-hosting-configuration_create\""
        );
        assert_eq!(
            scope_expr(&create, ""),
            "\"content-hosting-configuration_create\""
        );
    }
}
