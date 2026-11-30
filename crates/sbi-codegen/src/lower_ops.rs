//! Lowering of `paths` (operations) into the IR: parameters, request bodies and responses.
//!
//! Response model (see `docs/mapping-rules.md`): success/redirect statuses and error statuses with a
//! dedicated body each get a typed variant; the standard `application/problem+json` error responses
//! (4xx/5xx, shared across the corpus through `TS29571_CommonData`) are *collapsed* into one
//! catch-all `Problem` variant, because enumerating ~25,000 repeated `$ref`s would only bloat the code.

use crate::ir::{
    Body, CallbackOp, MediaClass, Operation, Param, ParamIn, Prim, RequestBody, ResponseVariant,
    Service, Ty,
};
use crate::loader::Value;
use crate::lower::{Cx, description, seq};
use crate::naming::{Registry, pascal, snake};

const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "patch", "options", "head", "trace",
];

pub(crate) fn classify(content_type: &str) -> MediaClass {
    let e = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if e.contains("json-patch") {
        MediaClass::JsonPatch
    } else if e.contains("merge-patch") {
        MediaClass::MergePatch
    } else if e == "application/problem+json" {
        MediaClass::Problem
    } else if matches!(
        e.as_str(),
        "multipart/related" | "multipart/mixed" | "multipart/parallel"
    ) {
        MediaClass::Multipart
    } else if e == "application/x-www-form-urlencoded" {
        MediaClass::Form
    } else if e == "application/json" || e.ends_with("+json") {
        MediaClass::Json
    } else {
        MediaClass::Binary
    }
}

fn class_suffix(c: MediaClass) -> &'static str {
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

fn status_name(code: u16) -> &'static str {
    match code {
        200 => "Ok",
        201 => "Created",
        202 => "Accepted",
        203 => "NonAuthoritative",
        204 => "NoContent",
        205 => "ResetContent",
        206 => "PartialContent",
        300 => "MultipleChoices",
        301 => "MovedPermanently",
        302 => "Found",
        303 => "SeeOther",
        304 => "NotModified",
        307 => "TemporaryRedirect",
        308 => "PermanentRedirect",
        400 => "BadRequest",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "NotFound",
        405 => "MethodNotAllowed",
        406 => "NotAcceptable",
        409 => "Conflict",
        410 => "Gone",
        411 => "LengthRequired",
        412 => "PreconditionFailed",
        413 => "ContentTooLarge",
        414 => "UriTooLong",
        415 => "UnsupportedMediaType",
        429 => "TooManyRequests",
        500 => "InternalServerError",
        501 => "NotImplemented",
        502 => "BadGateway",
        503 => "ServiceUnavailable",
        504 => "GatewayTimeout",
        _ => "Status",
    }
}

/// `{apiRoot}/namf-comm/v1` → `/namf-comm/v1`; a bare `{nrfApiRoot}` → ``.
fn base_path(doc: &Value) -> String {
    let url = doc
        .get("servers")
        .and_then(Value::as_sequence)
        .and_then(|s| s.first())
        .and_then(|s| s.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let rest = if url.starts_with('{') {
        url.find('}').map_or("", |i| &url[i + 1..])
    } else if let Some(i) = url.find("://") {
        url[i + 3..].find('/').map_or("", |j| &url[i + 3 + j..])
    } else {
        url
    };
    let rest = rest.trim_end_matches('/');
    if rest.is_empty() || rest.starts_with('/') {
        rest.to_string()
    } else {
        format!("/{rest}")
    }
}

/// First scope of the first OAuth2 requirement in `security`.
fn scope_of(sec: Option<&Value>) -> Option<String> {
    sec?.as_sequence()?
        .iter()
        .filter_map(Value::as_mapping)
        .flat_map(|m| m.iter())
        .filter(|(k, _)| {
            k.as_str()
                .is_some_and(|k| k.to_ascii_lowercase().contains("oauth"))
        })
        .filter_map(|(_, v)| v.as_sequence()?.first()?.as_str().map(str::to_string))
        .next()
}

/// OAuth2 scope sets of a `security` list; alternatives without scopes (`{}`) and non-OAuth2 schemes are
/// dropped.
fn scope_sets(sec: Option<&Value>) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for alt in sec.and_then(Value::as_sequence).into_iter().flatten() {
        for (k, v) in alt.as_mapping().into_iter().flatten() {
            if !k
                .as_str()
                .is_some_and(|k| k.to_ascii_lowercase().contains("oauth"))
            {
                continue;
            }
            let scopes: Vec<String> = v
                .as_sequence()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect();
            if !scopes.is_empty() && !out.contains(&scopes) {
                out.push(scopes);
            }
        }
    }
    out
}

fn placeholders(path: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = path;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else { break };
        let name = &rest[i + 1..i + j];
        // `{$request.body#/uri}` (some specs forget the `$`) is an OpenAPI runtime expression for callbacks,
        // not a path parameter
        if !name.starts_with('$') && !name.contains(['#', '/']) {
            out.push(name);
        }
        rest = &rest[i + j + 1..];
    }
    out
}

impl<'a> Cx<'a> {
    /// Runs `run` with `$ref`s resolving relative to `file` (synthesised types still land in `home`).
    fn in_file<R>(&mut self, file: &'a str, run: impl FnOnce(&mut Self) -> R) -> R {
        let saved = self.res;
        self.res = saved.in_file(file);
        let r = run(self);
        self.res = saved;
        r
    }

    /// Base path of a file that declares no `servers`: the one of the file whose `paths` point into this
    /// file with `$ref` (TS 29.504 `Nudr_DR` lists the paths of TS 29.505 / 29.519 this way). Empty when
    /// nothing refers to the file, or when the referring files disagree.
    fn inherited_base_path(&self) -> String {
        let prefix = format!("{}#", self.res.file);
        let mut found = std::collections::BTreeSet::new();
        for f in self.res.corpus.files.values() {
            if f.doc.get("servers").is_none() {
                continue;
            }
            let refers = f
                .doc
                .get("paths")
                .and_then(Value::as_mapping)
                .is_some_and(|paths| {
                    paths.values().any(|item| {
                        item.get("$ref")
                            .and_then(Value::as_str)
                            .is_some_and(|r| r.starts_with(&prefix))
                    })
                });
            if refers {
                found.insert(base_path(&f.doc));
            }
        }
        if found.len() == 1 {
            found.into_iter().next().unwrap_or_default()
        } else {
            String::new()
        }
    }

    pub(crate) fn lower_service(
        &mut self,
        doc: &'a Value,
        module_ident: &str,
    ) -> (Service, Vec<Operation>, Vec<CallbackOp>) {
        let client_ident = self.creg.alloc(&format!("{}Client", pascal(module_ident)));
        let mut service = Service {
            base_path: if doc.get("servers").is_some() {
                base_path(doc)
            } else {
                self.inherited_base_path()
            },
            scope: scope_of(doc.get("security")),
            client_ident,
        };
        let mut ops = Vec::new();
        let mut callbacks = Vec::new();
        let mut names = Registry::new();
        let mut callback_names = Registry::new();
        let mut skipped = 0;
        if let Some(paths) = doc.get("paths").and_then(Value::as_mapping) {
            for (p, item) in paths {
                let (Some(p), Some(map)) = (p.as_str(), item.as_mapping()) else {
                    continue;
                };
                if map.contains_key("$ref") {
                    skipped += 1;
                    continue;
                }
                for (m, op) in map {
                    let Some(m) = m.as_str().filter(|m| METHODS.contains(m)) else {
                        continue;
                    };
                    let o = self.lower_op(p, m, op, item, &mut names, None);
                    ops.push(o);
                    self.lower_callbacks(op, &mut callback_names, &mut callbacks);
                }
            }
        }
        if skipped > 0 {
            self.warnings.push(format!(
                "{skipped} path item(s) are `$ref`s to other files and were skipped"
            ));
        }
        if service.scope.is_none() {
            // no root-level `security`: use the first operation that declares an OAuth2 scope
            service.scope = doc
                .get("paths")
                .and_then(Value::as_mapping)
                .into_iter()
                .flat_map(|m| m.values())
                .filter_map(Value::as_mapping)
                .flat_map(|i| i.values())
                .find_map(|op| scope_of(op.get("security")));
        }
        (service, ops, callbacks)
    }

    /// The `callbacks:` of one operation: notifications the producer sends to consumer-supplied URIs.
    fn lower_callbacks(&mut self, op: &'a Value, names: &mut Registry, out: &mut Vec<CallbackOp>) {
        let Some(callbacks) = op.get("callbacks").and_then(Value::as_mapping) else {
            return;
        };
        for (name, by_expression) in callbacks {
            let Some(name) = name.as_str() else { continue };
            let Some(by_expression) = by_expression.as_mapping() else {
                self.warnings.push(format!(
                    "callback `{name}` is not an inline definition and was skipped"
                ));
                continue;
            };
            for (expression, item) in by_expression {
                let (Some(expression), Some(item_map)) = (expression.as_str(), item.as_mapping())
                else {
                    continue;
                };
                for (m, cop) in item_map {
                    let Some(m) = m.as_str().filter(|m| METHODS.contains(m)) else {
                        continue;
                    };
                    let o = self.lower_op(expression, m, cop, item, names, Some(name));
                    out.push(CallbackOp {
                        name: name.to_string(),
                        expression: expression.to_string(),
                        op: o,
                    });
                }
            }
        }
    }

    fn lower_op(
        &mut self,
        path: &str,
        method: &str,
        op: &'a Value,
        item: &'a Value,
        names: &mut Registry,
        fallback_name: Option<&str>,
    ) -> Operation {
        let operation_id = op
            .get("operationId")
            .and_then(Value::as_str)
            .map(str::to_string);
        let base = operation_id.as_deref().map(snake).unwrap_or_else(|| {
            snake(&fallback_name.map_or_else(|| format!("{method}_{path}"), str::to_string))
        });
        let name = names.alloc(&base);
        let pas = pascal(&name);
        let response_ident = self.creg.alloc(&format!("{pas}Response"));
        let options_ident = self.creg.alloc(&format!("{pas}Options"));

        // a callback's "path" is a runtime expression naming the URI: the whole URL, no path parameters
        let params = self.lower_params(path, &pas, item, op, fallback_name.is_some());
        let request = self.lower_request(&pas, op);
        let (responses, problem_ty) = self.lower_responses(&pas, op);

        let summary = op
            .get("summary")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string());
        Operation {
            name,
            operation_id,
            method: method.to_ascii_uppercase(),
            path: path.to_string(),
            doc: description(op).or(summary),
            params,
            request,
            responses,
            problem_ty,
            response_ident,
            options_ident,
            security: scope_sets(op.get("security").or(self.root_security)),
        }
    }

    fn lower_params(
        &mut self,
        path: &str,
        pas: &str,
        item: &'a Value,
        op: &'a Value,
        callback: bool,
    ) -> Vec<Param> {
        // path-item parameters first, operation parameters override by (name, in)
        let mut raw: Vec<(&'a str, &'a Value)> = Vec::new();
        for list in [seq(item, "parameters"), seq(op, "parameters")]
            .into_iter()
            .flatten()
        {
            for p in list {
                let resolved = match p.get("$ref").and_then(Value::as_str) {
                    Some(r) => self.res.component(r, "parameters"),
                    None => Some((self.res.file, p)),
                };
                let Some((f, pv)) = resolved else {
                    self.warnings
                        .push(format!("{pas}: unresolvable parameter reference dropped"));
                    continue;
                };
                let key = |v: &Value| {
                    (
                        v.get("name").and_then(Value::as_str).map(str::to_string),
                        v.get("in").and_then(Value::as_str).map(str::to_string),
                    )
                };
                raw.retain(|(_, e)| key(e) != key(pv));
                raw.push((f, pv));
            }
        }

        let mut used = Registry::new();
        for reserved in [
            "self", "body", "options", "path", "query", "req", "resp", "headers",
        ] {
            used.alloc(reserved);
        }
        let mut params = Vec::new();
        for (file, pv) in raw {
            let (Some(name), Some(loc)) = (
                pv.get("name").and_then(Value::as_str),
                pv.get("in").and_then(Value::as_str),
            ) else {
                continue;
            };
            let location = match loc {
                "path" => ParamIn::Path,
                "query" => ParamIn::Query,
                "header" => ParamIn::Header,
                _ => continue, // cookies are not used by SBI
            };
            let (schema, as_json) = match (
                pv.get("schema"),
                pv.get("content").and_then(Value::as_mapping),
            ) {
                (Some(s), _) => (s, false),
                (None, Some(c)) => match c.values().next().and_then(|m| m.get("schema")) {
                    Some(s) => (s, true),
                    None => (pv, true), // `content` without schema: any JSON
                },
                _ => continue,
            };
            let ty = if std::ptr::eq(schema, pv) {
                Ty::Prim(Prim::Json)
            } else {
                self.in_file(file, |cx| {
                    cx.lower_ty(&format!("{pas}{}", pascal(name)), schema)
                })
            };
            let style_form = pv
                .get("style")
                .and_then(Value::as_str)
                .is_none_or(|s| s == "form");
            let explode = pv
                .get("explode")
                .and_then(Value::as_bool)
                .unwrap_or(style_form);
            params.push(Param {
                name: name.to_string(),
                ident: used.alloc(&snake(name)),
                location,
                ty,
                required: location == ParamIn::Path
                    || pv.get("required").and_then(Value::as_bool).unwrap_or(false),
                explode,
                as_json,
                doc: description(pv),
            });
        }

        // path params in template order, then query, then header
        let order = if callback {
            Vec::new()
        } else {
            placeholders(path)
        };
        if !callback {
            // A spec may name a placeholder differently from its parameter (`{ueGroupId}` vs `externalGroupId`)
            // or not declare it at all. The URL needs a value for every placeholder, so a lone declared path
            // parameter without a placeholder is that placeholder, and otherwise it is a string.
            for n in &order {
                if params
                    .iter()
                    .any(|p| p.location == ParamIn::Path && p.name == *n)
                {
                    continue;
                }
                let loose: Vec<usize> = params
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.location == ParamIn::Path && !order.contains(&p.name.as_str())
                    })
                    .map(|(i, _)| i)
                    .collect();
                if let [i] = loose[..] {
                    self.warnings.push(format!(
                        "{pas}: path parameter `{}` is used for the placeholder `{n}` of `{path}`",
                        params[i].name
                    ));
                    params[i].name = (*n).to_string();
                    params[i].ident = used.alloc(&snake(n));
                } else {
                    self.warnings.push(format!(
                        "{pas}: path template `{path}` has no parameter `{n}`; it is a string"
                    ));
                    params.push(Param {
                        name: (*n).to_string(),
                        ident: used.alloc(&snake(n)),
                        location: ParamIn::Path,
                        ty: Ty::Prim(Prim::String),
                        required: true,
                        explode: false,
                        as_json: false,
                        doc: None,
                    });
                }
            }
            // a path parameter without a placeholder cannot be sent: `expand_path` refuses unused values
            let before = params.len();
            params.retain(|p| p.location != ParamIn::Path || order.contains(&p.name.as_str()));
            if params.len() != before {
                self.warnings.push(format!(
                    "{pas}: path parameter(s) of `{path}` without a placeholder were dropped"
                ));
            }
        }
        let rank = |p: &Param| match p.location {
            ParamIn::Path => (
                0,
                order
                    .iter()
                    .position(|n| *n == p.name)
                    .unwrap_or(usize::MAX),
            ),
            ParamIn::Query => (1, 0),
            ParamIn::Header => (2, 0),
        };
        params.sort_by_key(|p| rank(p));
        params
    }

    fn lower_bodies(&mut self, file: &'a str, content: Option<&'a Value>, hint: &str) -> Vec<Body> {
        let Some(content) = content.and_then(Value::as_mapping) else {
            return Vec::new();
        };
        let mut out: Vec<Body> = Vec::new();
        for (ct, media) in content {
            let Some(ct) = ct.as_str() else { continue };
            let mut class = classify(ct);
            if class == MediaClass::Form && media.get("schema").is_none() {
                class = MediaClass::Binary; // nothing to map the pairs to
            }
            if out.iter().any(|b| b.class == class) {
                continue;
            }
            let ty = match class {
                MediaClass::Multipart | MediaClass::Binary => None,
                _ => Some(match media.get("schema") {
                    Some(s) => self.in_file(file, |cx| {
                        cx.lower_ty(&format!("{hint}{}", class_suffix(class)), s)
                    }),
                    None => Ty::Prim(Prim::Json),
                }),
            };
            let form = match (class, media.get("schema")) {
                (MediaClass::Form, Some(s)) => {
                    self.res.in_file(file).form_fields(s, media.get("encoding"))
                }
                _ => Vec::new(),
            };
            out.push(Body {
                class,
                // a media range (`*/*`: a Nudsf block of any type) is not a type a message can carry
                content_type: if ct.contains('*') {
                    "application/octet-stream".to_string()
                } else {
                    ct.to_string()
                },
                ty,
                form,
            });
        }
        out
    }

    fn lower_request(&mut self, pas: &str, op: &'a Value) -> Option<RequestBody> {
        let rb = op.get("requestBody")?;
        let (file, rbv) = match rb.get("$ref").and_then(Value::as_str) {
            Some(r) => self.res.component(r, "requestBodies")?,
            None => (self.res.file, rb),
        };
        let bodies = self.lower_bodies(file, rbv.get("content"), &format!("{pas}Request"));
        if bodies.is_empty() {
            return None;
        }
        let enum_ident = (bodies.len() > 1).then(|| self.creg.alloc(&format!("{pas}Body")));
        Some(RequestBody {
            required: rbv
                .get("required")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            bodies,
            enum_ident,
        })
    }

    fn lower_responses(&mut self, pas: &str, op: &'a Value) -> (Vec<ResponseVariant>, Option<Ty>) {
        let mut out: Vec<ResponseVariant> = Vec::new();
        let mut problem_ty: Option<Ty> = None;
        let Some(responses) = op.get("responses").and_then(Value::as_mapping) else {
            return (out, None);
        };
        for (k, r) in responses {
            let Some(code) = k
                .as_u64()
                .map(|c| c as u16)
                .or_else(|| k.as_str().and_then(|s| s.parse().ok()))
            else {
                continue;
            };
            let resolved = match r.get("$ref").and_then(Value::as_str) {
                Some(rf) => self.res.component(rf, "responses"),
                None => Some((self.res.file, r)),
            };
            let Some((file, rv)) = resolved else {
                self.warnings.push(format!(
                    "{pas}: unresolvable response {code} reference dropped"
                ));
                continue;
            };
            let ident = format!("{}{code}", status_name(code));
            let mut bodies =
                self.lower_bodies(file, rv.get("content"), &format!("{pas}Response{code}"));
            // a form is only understood as a request; an answer in that media type is raw bytes
            for b in bodies.iter_mut().filter(|b| b.class == MediaClass::Form) {
                b.class = MediaClass::Binary;
                b.ty = None;
                b.form.clear();
            }
            let mut seen = Vec::new();
            bodies.retain(|b| {
                let new = !seen.contains(&b.class);
                seen.push(b.class);
                new
            });
            if let Some(Body { ty: Some(t), .. }) =
                bodies.iter().find(|b| b.class == MediaClass::Problem)
                && problem_ty.is_none()
            {
                problem_ty = Some(t.clone());
            }
            if code >= 400 && bodies.iter().all(|b| b.class == MediaClass::Problem) {
                continue; // collapsed into the generic `Problem` variant
            }
            let enum_ident =
                (bodies.len() > 1).then(|| self.creg.alloc(&format!("{pas}{ident}Body")));
            let headers = rv
                .get("headers")
                .and_then(Value::as_mapping)
                .map(|h| {
                    h.keys()
                        .filter_map(|k| k.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            out.push(ResponseVariant {
                status: code,
                ident,
                bodies,
                enum_ident,
                headers,
                doc: description(rv),
            });
        }
        out.sort_by_key(|v| v.status);
        (out, problem_ty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_media_types() {
        assert_eq!(classify("application/json"), MediaClass::Json);
        assert_eq!(classify("application/3gppHal+json"), MediaClass::Json);
        assert_eq!(
            classify("application/json-patch+json"),
            MediaClass::JsonPatch
        );
        assert_eq!(
            classify("application/3gpp-json-patch+json"),
            MediaClass::JsonPatch
        );
        assert_eq!(
            classify("application/merge-patch+json"),
            MediaClass::MergePatch
        );
        assert_eq!(
            classify("application/problem+json; charset=utf-8"),
            MediaClass::Problem
        );
        assert_eq!(classify("multipart/related"), MediaClass::Multipart);
        assert_eq!(classify("multipart/mixed"), MediaClass::Multipart);
        assert_eq!(
            classify("Multipart/Parallel; boundary=x"),
            MediaClass::Multipart
        );
        assert_eq!(classify("application/x-pem-file"), MediaClass::Binary);
        assert_eq!(classify("*/*"), MediaClass::Binary);
    }

    #[test]
    fn base_paths() {
        let y = |u: &str| {
            serde_yaml_ng::from_str::<Value>(&format!("servers: [{{url: '{u}'}}]")).unwrap()
        };
        assert_eq!(base_path(&y("{apiRoot}/namf-comm/v1")), "/namf-comm/v1");
        assert_eq!(base_path(&y("{nrfApiRoot}")), "");
        assert_eq!(base_path(&y("https://example.com/x/v2/")), "/x/v2");
        assert_eq!(base_path(&y("{apiRoot}/")), "");
    }

    #[test]
    fn path_placeholders() {
        assert_eq!(placeholders("/a/{x}/b/{y}"), ["x", "y"]);
        assert!(placeholders("/a").is_empty());
    }
}
