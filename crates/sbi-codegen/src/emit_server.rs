//! IR → `server.rs`: the provider side of a service.
//!
//! ```text
//! struct MyNrf { … }
//! impl NnrfNfManagementService for MyNrf {
//!     async fn get_nf_instance(&self, nf_instance_id: String, options: GetNfInstanceOptions) -> GetNfInstanceResponse { … }
//! }                                   // everything not overridden answers 501
//! let app = nnrf_nf_management::server::router(Arc::new(MyNrf { … }));   // axum::Router
//! ```
//!
//! Handlers return the same `<Op>Response` enum a client receives; `into_outgoing()` turns it into the
//! reply. Parsing of path/query/header/body values lives in `sbi_core::serve`.

use std::fmt::Write as _;

use anyhow::{Context, Result};

use crate::emit::{self, EmitCtx};
use crate::ir::{Body, CallbackOp, MediaClass, Module, Operation, Param, ParamIn};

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

/// `Json` / `Binary` / … as the `MediaKind` variant to match on.
fn kind_variant(c: MediaClass) -> &'static str {
    class_variant(c)
}

/// The route each callback is mounted at, in the order of `callbacks`. A callback whose expression fixes a
/// path (`{$request.body#/notificationUri}/update`) is mounted at that path, because that is where a
/// standard producer posts; the others, and a second callback with the same path and method, at
/// `/<operation name>`. Routes never repeat (axum panics on a duplicate).
pub fn callback_routes(callbacks: &[CallbackOp]) -> Vec<String> {
    let mut used: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    let mut routes = vec![String::new(); callbacks.len()];
    for fixed_path_first in [true, false] {
        for (i, cb) in callbacks.iter().enumerate() {
            let suffix = cb.path_suffix();
            if suffix.is_some() != fixed_path_first {
                continue;
            }
            let mut route = suffix.map_or_else(|| format!("/{}", cb.op.name), str::to_string);
            if used.contains(&(route.clone(), cb.op.method.clone())) {
                route = format!("/{}", cb.op.name);
            }
            while used.contains(&(route.clone(), cb.op.method.clone())) {
                route.push('_');
            }
            used.insert((route.clone(), cb.op.method.clone()));
            routes[i] = route;
        }
    }
    routes
}

pub fn notifier_ident(client_ident: &str) -> String {
    format!(
        "{}Notifier",
        client_ident.strip_suffix("Client").unwrap_or(client_ident)
    )
}

/// `<Module>Client` → `<Module>Notifications` (the trait a notification *receiver* implements).
pub fn notifications_ident(client_ident: &str) -> String {
    format!(
        "{}Notifications",
        client_ident.strip_suffix("Client").unwrap_or(client_ident)
    )
}

/// `<Module>Client` → `<Module>Service`.
pub fn service_ident(client_ident: &str) -> String {
    format!(
        "{}Service",
        client_ident.strip_suffix("Client").unwrap_or(client_ident)
    )
}

fn arg_ty(ctx: &EmitCtx, p: &Param) -> String {
    ctx.ty(&p.ty)
}

/// The owned type the handler receives for the request body, and the expression extracting it.
fn body_extraction(op: &Operation, ctx: &EmitCtx) -> Option<(String, String)> {
    let rb = op.request.as_ref()?;
    let one = |b: &Body| match b.class {
        MediaClass::Multipart => "req.multipart()?".to_string(),
        MediaClass::Binary => "req.bytes()".to_string(),
        MediaClass::Form => format!("req.form({})?", crate::emit_client::form_fields(b)),
        _ => "req.json()?".to_string(),
    };
    let (ty, expr) = match (&rb.enum_ident, rb.bodies.first()) {
        (Some(e), _) => {
            let fallback = rb.bodies.first().expect("non-empty");
            let mut arms: Vec<String> = rb
                .bodies
                .iter()
                .skip(1)
                .map(|b| {
                    format!(
                        "::std::option::Option::Some({CORE}::headers::MediaKind::{}) => {e}::{}({})",
                        kind_variant(b.class),
                        class_variant(b.class),
                        one(b)
                    )
                })
                .collect();
            arms.push(format!(
                "_ => {e}::{}({})",
                class_variant(fallback.class),
                one(fallback)
            ));
            (
                e.clone(),
                format!("match req.media_kind() {{ {} }}", arms.join(", ")),
            )
        }
        (None, Some(b)) => {
            let ty = match b.class {
                MediaClass::Multipart => format!("{CORE}::multipart_related::MultipartRelated"),
                MediaClass::Binary => "::std::vec::Vec<u8>".to_string(),
                _ => {
                    b.ty.as_ref()
                        .map_or_else(|| "::serde_json::Value".to_string(), |t| ctx.ty(t))
                }
            };
            (ty, one(b))
        }
        (None, None) => return None,
    };
    Some(if rb.required {
        (ty, expr)
    } else {
        (
            format!("::std::option::Option<{ty}>"),
            format!(
                "if req.has_body() {{ ::std::option::Option::Some({expr}) }} else {{ ::std::option::Option::None }}"
            ),
        )
    })
}

/// Expression reading parameter `p` from the request; `required` selects the non-`Option` form.
fn param_expr(ctx: &EmitCtx, p: &Param, required: bool) -> String {
    let list = ctx.is_list(&p.ty);
    let suffix = if required { "require" } else { "get" };
    match p.location {
        ParamIn::Path if list => format!("req.path_csv({:?})?", p.name),
        ParamIn::Path => format!("req.path({:?})?", p.name),
        ParamIn::Header => {
            let json = if p.as_json { "_json" } else { "" };
            if required {
                format!("req.require_header{json}({:?})?", p.name)
            } else {
                format!("req.header{json}({:?})?", p.name)
            }
        }
        ParamIn::Query => {
            let kind = if p.as_json {
                "_json"
            } else if list {
                if p.explode { "_exploded" } else { "_csv" }
            } else {
                ""
            };
            format!("query.{suffix}{kind}({:?})?", p.name)
        }
    }
}

fn handler(out: &mut String, ctx: &EmitCtx, svc: &str, op: &Operation, prefix: &str) {
    let required: Vec<&Param> = op.params.iter().filter(|p| p.required).collect();
    let optional: Vec<&Param> = op.params.iter().filter(|p| !p.required).collect();
    if prefix == "h" {
        // service operations are guarded by the router's `ScopeAuthorizer`; callbacks are not
        let sets: Vec<String> = op
            .security
            .iter()
            .map(|alt| {
                format!(
                    "&[{}]",
                    alt.iter()
                        .map(|s| format!("{s:?}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect();
        let _ = writeln!(
            out,
            "const SCOPES_{}: &[&[&str]] = &[{}];\n",
            op.name.to_uppercase(),
            sets.join(", ")
        );
        let _ = writeln!(
            out,
            "async fn {prefix}_{}<S: {svc}, A: {CORE}::serve::ScopeAuthorizer>(state: &{CORE}::serve::Guarded<S, A>, req: {CORE}::serve::Incoming) -> {CORE}::serve::Outgoing {{\n    if let ::std::result::Result::Err(p) = state.authorizer.authorize(&req.headers, SCOPES_{}) {{\n        return {CORE}::serve::problem_reply(p);\n    }}\n    let svc = &*state.service;",
            op.name,
            op.name.to_uppercase()
        );
    } else {
        let _ = writeln!(
            out,
            "async fn {prefix}_{}<S: {svc}>(svc: &S, req: {CORE}::serve::Incoming) -> {CORE}::serve::Outgoing {{",
            op.name
        );
    }
    let _ = writeln!(
        out,
        "    let args = (|| -> ::std::result::Result<_, {CORE}::problem::GenericProblem> {{"
    );
    if op.params.iter().any(|p| p.location == ParamIn::Query) {
        let _ = writeln!(out, "        let query = req.query();");
    }
    let mut names: Vec<String> = Vec::new();
    for p in &required {
        let _ = writeln!(
            out,
            "        let {}: {} = {};",
            p.ident,
            arg_ty(ctx, p),
            param_expr(ctx, p, true)
        );
        names.push(p.ident.clone());
    }
    if let Some((ty, expr)) = body_extraction(op, ctx) {
        let _ = writeln!(out, "        let body: {ty} = {expr};");
        names.push("body".into());
    }
    if !optional.is_empty() {
        let fields: Vec<String> = optional
            .iter()
            .map(|p| format!("{}: {}", p.ident, param_expr(ctx, p, false)))
            .collect();
        let _ = writeln!(
            out,
            "        let options = {} {{ {} }};",
            op.options_ident,
            fields.join(", ")
        );
        names.push("options".into());
    }
    let args = names.join(", ");
    // a tuple for 0 or 2+ values; a bare value for one (parentheses would trigger `unused_parens`)
    let tuple = if names.len() == 1 {
        args.clone()
    } else {
        format!("({args})")
    };
    let _ = writeln!(
        out,
        "        ::std::result::Result::Ok({tuple})\n    }})();"
    );
    let _ = writeln!(
        out,
        "    match args {{\n        ::std::result::Result::Ok({tuple}) => svc.{}({args}).await.into_outgoing(),\n        ::std::result::Result::Err(p) => {CORE}::serve::problem_reply(p),\n    }}\n}}\n",
        op.name
    );
}

fn trait_method(out: &mut String, ctx: &EmitCtx, op: &Operation) {
    let mut args: Vec<String> = Vec::new();
    for p in op.params.iter().filter(|p| p.required) {
        args.push(format!("{}: {}", p.ident, arg_ty(ctx, p)));
    }
    if let Some((ty, _)) = body_extraction(op, ctx) {
        args.push(format!("body: {ty}"));
    }
    if op.params.iter().any(|p| !p.required) {
        args.push(format!("options: {}", op.options_ident));
    }
    let mut text = op.doc.clone().unwrap_or_default();
    if !text.is_empty() {
        text.push_str("\n\n");
    }
    text.push_str(&format!("`{} {}`", op.method, op.path));
    for line in text.lines() {
        let line = line.trim();
        let _ = if line.is_empty() {
            writeln!(out, "    ///")
        } else {
            writeln!(out, "    /// {line}")
        };
    }
    let _ = writeln!(
        out,
        "    fn {}(&self{}{}) -> impl ::std::future::Future<Output = {}> + ::std::marker::Send {{\n        async move {{ {}::Other({CORE}::serve::not_implemented({:?})) }}\n    }}\n",
        op.name,
        if args.is_empty() { "" } else { ", " },
        args.join(", "),
        op.response_ident,
        op.response_ident,
        op.operation_id.as_deref().unwrap_or(&op.name)
    );
}

/// Source of `<module>/server.rs`.
pub fn server_rs(m: &Module, ctx: &EmitCtx, commit: &str) -> Result<String> {
    let svc = service_ident(&m.service.client_ident);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Provider side of `{}` (module `{}`).",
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
        "/// Implement the operations your NF provides; every other operation answers `501 Not Implemented`.\npub trait {svc}: ::std::marker::Send + ::std::marker::Sync + 'static {{"
    );
    for op in &m.ops {
        trait_method(&mut out, ctx, op);
    }
    let _ = writeln!(out, "}}\n");

    for op in &m.ops {
        handler(&mut out, ctx, &svc, op, "h");
    }

    let _ = writeln!(
        out,
        "/// Routes of the service (including its base path `{}`) as an axum router; OAuth2 is not enforced.\npub fn router<S: {svc}>(service: ::std::sync::Arc<S>) -> {CORE}::server::Router {{\n    router_with(service, {CORE}::serve::AllowAll)\n}}\n\n/// Like [`router`], but asks `authorizer` before every operation, passing the OAuth2 scope sets the spec\n/// accepts for it (`SCOPES_<OPERATION>`).\npub fn router_with<S: {svc}, A: {CORE}::serve::ScopeAuthorizer>(service: ::std::sync::Arc<S>, authorizer: A) -> {CORE}::server::Router {{\n    let state = ::std::sync::Arc::new({CORE}::serve::Guarded {{ service, authorizer }});\n    let mut router = {CORE}::server::Router::new();",
        m.service.base_path
    );
    for op in &m.ops {
        let _ = writeln!(
            out,
            "    router = {CORE}::server::add_route(router, {:?}, {CORE}::http::Method::{}, state.clone(), |s: ::std::sync::Arc<{CORE}::serve::Guarded<S, A>>, req: {CORE}::serve::Incoming| async move {{ h_{}(&*s, req).await }});",
            op.path, op.method, op.name
        );
    }
    let serves_root = m.ops.iter().any(|op| op.path == "/");
    let _ = writeln!(
        out,
        "    {CORE}::server::nest_base(router, super::BASE_PATH, {serves_root})\n}}"
    );

    if !m.callbacks.is_empty() {
        let recv = notifications_ident(&m.service.client_ident);
        let _ = writeln!(
            out,
            "\n/// Receives the notifications (callbacks) this service's producers send. Operations you do not\n/// override answer `501 Not Implemented`.\npub trait {recv}: ::std::marker::Send + ::std::marker::Sync + 'static {{"
        );
        let routes = callback_routes(&m.callbacks);
        for (cb, route) in m.callbacks.iter().zip(&routes) {
            let mut op = cb.op.clone();
            op.doc = Some(format!(
                "Callback `{}` (the sender takes the URI from `{}`).",
                cb.name, cb.expression
            ));
            op.path = route.clone();
            trait_method(&mut out, ctx, &op);
        }
        let _ = writeln!(out, "}}\n");
        for cb in &m.callbacks {
            handler(&mut out, ctx, &recv, &cb.op, "hc");
        }
        let _ = writeln!(
            out,
            "/// Routes for receiving notifications. A callback whose spec expression fixes a path\n/// (`{{$request.body#/notificationUri}}/update`) is mounted at that path, the others at `/<operation name>`.\n/// Publish the URL of the router's root (behind whatever prefix you nest it under) as the callback URI\n/// for the first kind, and the full URL of the route for the second.\npub fn callback_router<S: {recv}>(service: ::std::sync::Arc<S>) -> {CORE}::server::Router {{\n    let mut router = {CORE}::server::Router::new();"
        );
        for (cb, route) in m.callbacks.iter().zip(&routes) {
            let _ = writeln!(
                out,
                "    router = {CORE}::server::add_route(router, {route:?}, {CORE}::http::Method::{}, service.clone(), |s: ::std::sync::Arc<S>, req: {CORE}::serve::Incoming| async move {{ hc_{}(&*s, req).await }});",
                cb.op.method, cb.op.name
            );
        }
        let _ = writeln!(out, "    {CORE}::server::with_problem_errors(router)\n}}");
    }

    emit::validate(&out).with_context(|| format!("emitting server for {}", m.file))?;
    Ok(out)
}
