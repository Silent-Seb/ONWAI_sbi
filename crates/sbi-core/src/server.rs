//! Server-side helpers for generated axum routers (feature `axum`).
//!
//! Generated code owns routing and per-operation extraction; this module supplies the pieces they share:
//! problem responses, JSON body decoding with SBI-appropriate errors, and the OAuth2 scope hook.

use axum::body::Body;
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use http::header::{CONTENT_ENCODING, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::headers::{self, APPLICATION_JSON, APPLICATION_PROBLEM_JSON};
use crate::problem::GenericProblem;

/// A [`GenericProblem`] rendered as `application/problem+json` with its own status code.
#[derive(Debug, Clone)]
pub struct ProblemResponse(pub GenericProblem);

impl From<GenericProblem> for ProblemResponse {
    fn from(p: GenericProblem) -> Self {
        ProblemResponse(p)
    }
}

impl IntoResponse for ProblemResponse {
    fn into_response(self) -> Response {
        let status = self
            .0
            .status
            .and_then(|s| StatusCode::from_u16(s).ok())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        json_response(status, APPLICATION_PROBLEM_JSON, &self.0)
    }
}

/// Serialises `value` as the body of a response with the given status and content type.
pub fn json_response<T: Serialize + ?Sized>(
    status: StatusCode,
    content_type: &str,
    value: &T,
) -> Response {
    match serde_json::to_vec(value) {
        Ok(bytes) => {
            let mut resp = Response::new(Body::from(bytes));
            *resp.status_mut() = status;
            if let Ok(v) = HeaderValue::from_str(content_type) {
                resp.headers_mut().insert(CONTENT_TYPE, v);
            }
            resp
        }
        Err(e) => ProblemResponse(GenericProblem::internal(format!(
            "response serialisation failed: {e}"
        )))
        .into_response(),
    }
}

/// `200 OK` / `201 Created` etc. with an `application/json` body.
pub fn json_ok<T: Serialize + ?Sized>(status: StatusCode, value: &T) -> Response {
    json_response(status, APPLICATION_JSON, value)
}

/// Decodes a request body that must be JSON (`application/json` or a `+json` type).
pub fn decode_json<T: DeserializeOwned>(
    request_headers: &HeaderMap,
    body: &Bytes,
) -> Result<T, ProblemResponse> {
    match request_headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    {
        Some(ct) if headers::is_json(ct) => {}
        other => {
            return Err(GenericProblem::unsupported_media_type(format!(
                "expected a JSON body, got {other:?}"
            ))
            .into());
        }
    }
    serde_json::from_slice(body).map_err(|e| GenericProblem::bad_request(e.to_string()).into())
}

pub use crate::serve::{AllowAll, ScopeAuthorizer};

pub use axum::Router;

/// Converts a framework-agnostic reply into an axum response.
pub fn into_axum(reply: crate::serve::Outgoing) -> Response {
    let mut resp = Response::new(Body::from(reply.body));
    *resp.status_mut() = reply.status;
    *resp.headers_mut() = reply.headers;
    resp
}

fn method_filter(m: &http::Method) -> Option<axum::routing::MethodFilter> {
    use axum::routing::MethodFilter as F;
    Some(match *m {
        http::Method::GET => F::GET,
        http::Method::PUT => F::PUT,
        http::Method::POST => F::POST,
        http::Method::DELETE => F::DELETE,
        http::Method::PATCH => F::PATCH,
        http::Method::OPTIONS => F::OPTIONS,
        http::Method::HEAD => F::HEAD,
        http::Method::TRACE => F::TRACE,
        _ => return None,
    })
}

/// One piece of a path segment: literal text or a `{placeholder}`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Lit(String),
    Param(String),
}

/// Splits an OpenAPI path template into segments of pieces (`/{className}={id}` is one segment with
/// the pieces `{className}`, `=`, `{id}`).
fn parse_template(path: &str) -> Vec<Vec<Piece>> {
    path.trim_start_matches('/')
        .split('/')
        .map(|seg| {
            let mut pieces = Vec::new();
            let mut rest = seg;
            while !rest.is_empty() {
                match rest.find('{') {
                    Some(0) => match rest.find('}') {
                        Some(end) => {
                            pieces.push(Piece::Param(rest[1..end].to_string()));
                            rest = &rest[end + 1..];
                        }
                        // an unclosed `{` is plain text, not a placeholder
                        None => {
                            pieces.push(Piece::Lit(rest.to_string()));
                            rest = "";
                        }
                    },
                    Some(i) => {
                        pieces.push(Piece::Lit(rest[..i].to_string()));
                        rest = &rest[i..];
                    }
                    None => {
                        pieces.push(Piece::Lit(rest.to_string()));
                        rest = "";
                    }
                }
            }
            pieces
        })
        .collect()
}

/// Prefix of the axum parameter that captures a whole segment of a template.
const SEGMENT_PARAM: &str = "sbi_seg";

/// The axum route for a template: every segment with a placeholder becomes one capture `{sbi_segN}`.
///
/// axum allows one parameter per segment (`/{className}={id}` panics) and rejects two routes whose paths
/// differ only in a parameter name (`/{a}` and `/{b}`), both of which occur in the specs (TS 28.532).
/// Capturing whole segments under positional names makes equal shapes one route; the handler then splits
/// the captured text into the template's named placeholders ([`bind_segment`]).
fn axum_path(template: &[Vec<Piece>]) -> String {
    let mut out = String::new();
    for (i, seg) in template.iter().enumerate() {
        out.push('/');
        if seg.iter().any(|p| matches!(p, Piece::Param(_))) {
            out.push_str(&format!("{{{SEGMENT_PARAM}{i}}}"));
        } else {
            for p in seg {
                if let Piece::Lit(l) = p {
                    out.push_str(l);
                }
            }
        }
    }
    out
}

/// Splits `text` (one captured path segment) into the placeholders of `pieces`; `None` when the literals
/// of the template do not occur in it.
fn bind_segment(pieces: &[Piece], text: &str) -> Option<Vec<(String, String)>> {
    let mut out = Vec::new();
    let mut rest = text;
    let mut i = 0;
    while i < pieces.len() {
        match &pieces[i] {
            Piece::Lit(l) => {
                rest = rest.strip_prefix(l.as_str())?;
                i += 1;
            }
            Piece::Param(name) => {
                let value = match pieces.get(i + 1) {
                    Some(Piece::Lit(l)) => {
                        let at = rest.find(l.as_str())?;
                        let v = &rest[..at];
                        rest = &rest[at..];
                        v
                    }
                    _ => std::mem::take(&mut rest),
                };
                out.push((name.clone(), value.to_string()));
                i += 1;
            }
        }
    }
    rest.is_empty().then_some(out)
}

/// Largest request body a generated router reads unless a [`BodyLimit`] says otherwise (16 MiB).
pub const DEFAULT_BODY_LIMIT: usize = 16 << 20;

/// Request-body limit in bytes. Add it as a request extension to change [`DEFAULT_BODY_LIMIT`]:
/// `router.layer(axum::Extension(BodyLimit(64 << 20)))`. A larger body is answered with a `413`
/// `application/problem+json` and never reaches the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyLimit(pub usize);

/// Mounts `handler` at `path` (OpenAPI `{param}` syntax, which axum shares) for one HTTP method. The
/// handler receives the parsed [`crate::serve::Incoming`] and returns the reply to send.
///
/// # Panics
/// Like axum itself, panics if the same method and path are registered twice, or for an HTTP method
/// axum does not support.
pub fn add_route<S, F, Fut>(
    router: Router,
    path: &str,
    method: http::Method,
    service: std::sync::Arc<S>,
    handler: F,
) -> Router
where
    S: Send + Sync + 'static,
    F: Fn(std::sync::Arc<S>, crate::serve::Incoming) -> Fut + Clone + Send + Sync + 'static,
    Fut: std::future::Future<Output = crate::serve::Outgoing> + Send + 'static,
{
    use axum::extract::{RawPathParams, RawQuery, rejection::RawPathParamsRejection};
    let filter =
        method_filter(&method).unwrap_or_else(|| panic!("unsupported HTTP method {method}"));
    let template = std::sync::Arc::new(parse_template(path));
    let route = axum_path(&template);
    let on_request = move |params: Result<RawPathParams, RawPathParamsRejection>,
                           RawQuery(query): RawQuery,
                           request: axum::extract::Request| {
        let (service, handler, template) = (service.clone(), handler.clone(), template.clone());
        // parameters of an enclosing `nest` keep their names; captured segments are split by the template
        let mut path_params = std::collections::HashMap::new();
        let mut segments = Vec::new();
        // a captured value that is not UTF-8 after percent-decoding is rejected by axum
        let undecodable = params.is_err();
        for (k, v) in params.iter().flat_map(|p| p.iter()) {
            match k
                .strip_prefix(SEGMENT_PARAM)
                .and_then(|i| i.parse::<usize>().ok())
            {
                Some(i) => segments.push((i, v.to_string())),
                None => {
                    path_params.insert(k.to_string(), v.to_string());
                }
            }
        }
        let mut mismatch = false;
        for (i, text) in segments {
            match template.get(i).and_then(|seg| bind_segment(seg, &text)) {
                Some(bound) => path_params.extend(bound),
                None => mismatch = true,
            }
        }
        async move {
            if undecodable {
                let p = GenericProblem::bad_request(
                    "a path parameter is not valid UTF-8 after percent-decoding",
                );
                return into_axum(crate::serve::problem_reply(p));
            }
            if mismatch {
                let p = GenericProblem::new(404, "Not Found")
                    .detail("the path does not match the resource template");
                return into_axum(crate::serve::problem_reply(p));
            }
            let limit = request
                .extensions()
                .get::<BodyLimit>()
                .map_or(DEFAULT_BODY_LIMIT, |l| l.0);
            let (parts, body) = request.into_parts();
            let body = match axum::body::to_bytes(body, limit).await {
                Ok(b) => b,
                Err(e) => {
                    let p = GenericProblem::new(413, "Payload Too Large")
                        .detail(format!("the request body is over {limit} bytes: {e}"));
                    return into_axum(crate::serve::problem_reply(p));
                }
            };
            // TS 29.500 clause 6.9: producers support gzip request bodies; the handler gets the plain bytes
            let mut headers = parts.headers;
            let encoding = headers
                .get(CONTENT_ENCODING)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string);
            let body = match crate::encoding::decode_body(encoding.as_deref(), body, limit) {
                Ok(b) => b,
                Err(e) => {
                    let p = match e {
                        crate::encoding::DecodeError::Unsupported(_) => {
                            GenericProblem::unsupported_media_type(e.to_string())
                        }
                        crate::encoding::DecodeError::TooLarge => {
                            GenericProblem::new(413, "Payload Too Large").detail(e.to_string())
                        }
                        crate::encoding::DecodeError::Corrupt(_) => {
                            GenericProblem::bad_request(e.to_string())
                        }
                    };
                    return into_axum(crate::serve::problem_reply(p));
                }
            };
            if encoding.is_some() {
                headers.remove(CONTENT_ENCODING);
                headers.remove(http::header::CONTENT_LENGTH);
            }
            let incoming = crate::serve::Incoming {
                path_params,
                query,
                headers,
                body,
            };
            into_axum(handler(service, incoming).await)
        }
    };
    router.route(&route, axum::routing::on(filter, on_request))
}

/// Nests `router` under the service's base path (`/namf-comm/v1`); an empty base path leaves it as is.
///
/// `serves_root`: the service has the spec path `/`. It then answers both at `/namf-comm/v1` and at
/// `/namf-comm/v1/`: a spec path `/` is appended to the base path, so a client following the spec sends the
/// slash, while axum nests the root route without it. A service without a root adds no route for it, so
/// routers that share a base path (the Nudr data modules all live under `/nudr-dr/v2`) can be merged into
/// one `Router`.
pub fn nest_base(router: Router, base_path: &str, serves_root: bool) -> Router {
    with_problem_errors(nest_base_only(router, base_path, serves_root))
}

fn nest_base_only(router: Router, base_path: &str, serves_root: bool) -> Router {
    let base = base_path.trim_end_matches('/');
    if base.is_empty() {
        return router;
    }
    if !serves_root {
        return Router::new().nest(base, router);
    }
    let inner = router.clone();
    let root_with_slash = move |mut request: axum::extract::Request| {
        use tower::ServiceExt;
        let inner = inner.clone();
        async move {
            let target = match request.uri().query() {
                Some(q) => format!("/?{q}"),
                None => "/".to_string(),
            };
            if let Ok(uri) = target.parse() {
                *request.uri_mut() = uri;
            }
            match inner.oneshot(request).await {
                Ok(response) => response,
                Err(never) => match never {},
            }
        }
    };
    Router::new()
        .nest(base, router)
        .route(&format!("{base}/"), axum::routing::any(root_with_slash))
}

/// Makes the router's own `404` (no such path) and `405` (path exists, not for this method) answers
/// `application/problem+json` like every other error of an SBI service (TS 29.500 clause 5.2.7); axum
/// sends them with an empty body. `Allow` of a `405` is kept. The generated routers apply this.
pub fn with_problem_errors(router: Router) -> Router {
    router.layer(axum::middleware::map_response(problem_for_bare_errors))
}

async fn problem_for_bare_errors(response: Response) -> Response {
    let status = response.status();
    let routing_miss = (status == StatusCode::NOT_FOUND
        || status == StatusCode::METHOD_NOT_ALLOWED)
        && !response.headers().contains_key(CONTENT_TYPE)
        // only axum's own answers: no content type and no body at all
        && axum::body::HttpBody::is_end_stream(response.body());
    if !routing_miss {
        return response;
    }
    let problem = if status == StatusCode::NOT_FOUND {
        GenericProblem::new(404, "Not Found").detail("no resource at this path")
    } else {
        GenericProblem::new(405, "Method Not Allowed")
            .detail("the resource does not support this HTTP method")
    };
    let mut out = into_axum(crate::serve::problem_reply(problem));
    if let Some(allow) = response.headers().get(http::header::ALLOW) {
        out.headers_mut().insert(http::header::ALLOW, allow.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn problem_response_has_status_and_media_type() {
        let resp = ProblemResponse(GenericProblem::not_implemented("Foo")).into_response();
        assert_eq!(resp.status(), StatusCode::NOT_IMPLEMENTED);
        assert_eq!(resp.headers()[CONTENT_TYPE], APPLICATION_PROBLEM_JSON);
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let p: GenericProblem = serde_json::from_slice(&body).unwrap();
        assert_eq!(p.status, Some(501));
    }

    #[test]
    fn decode_json_checks_media_type_and_syntax() {
        let mut h = HeaderMap::new();
        assert_eq!(
            decode_json::<serde_json::Value>(&h, &Bytes::from_static(b"{}"))
                .unwrap_err()
                .0
                .status,
            Some(415)
        );
        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        assert_eq!(
            decode_json::<serde_json::Value>(&h, &Bytes::from_static(b"{"))
                .unwrap_err()
                .0
                .status,
            Some(400)
        );
        assert!(decode_json::<serde_json::Value>(&h, &Bytes::from_static(b"{}")).is_ok());
    }

    #[test]
    fn templates_become_one_capture_per_segment() {
        let t = parse_template("/{className}={id}");
        assert_eq!(axum_path(&t), "/{sbi_seg0}");
        assert_eq!(
            axum_path(&parse_template("/{URI-LDN-first-part}")),
            "/{sbi_seg0}"
        );
        assert_eq!(
            axum_path(&parse_template("/ue-contexts/{ueContextId}/assign-ebi")),
            "/ue-contexts/{sbi_seg1}/assign-ebi"
        );
        assert_eq!(axum_path(&parse_template("/")), "/");
    }

    #[test]
    fn a_malformed_template_does_not_panic() {
        for path in ["/a/{", "/{", "/a/{x", "/{}/x", "/a/}{", "/{{x}}"] {
            let template = parse_template(path);
            let _ = axum_path(&template);
        }
        assert_eq!(
            parse_template("/a/{x"),
            vec![vec![Piece::Lit("a".into())], vec![Piece::Lit("{x".into())]]
        );
    }

    #[test]
    fn captured_segments_are_split_by_the_template() {
        let t = parse_template("/{className}={id}");
        let got = bind_segment(&t[0], "ManagedElement=1,Foo=a=b").unwrap();
        assert_eq!(
            got,
            vec![
                ("className".to_string(), "ManagedElement".to_string()),
                ("id".to_string(), "1,Foo=a=b".to_string())
            ]
        );
        assert!(bind_segment(&t[0], "no-equals-sign").is_none());
        let t = parse_template("/{a}");
        assert_eq!(
            bind_segment(&t[0], "x y").unwrap(),
            vec![("a".into(), "x y".into())]
        );
    }

    #[tokio::test]
    async fn same_shaped_templates_share_a_route_and_bind_their_own_names() {
        use tower::ServiceExt;
        let h = |name: &'static str| {
            move |_s: std::sync::Arc<()>, req: crate::serve::Incoming| async move {
                let mut got: Vec<_> = req.path_params.into_iter().collect();
                got.sort();
                crate::serve::json_reply(200, HeaderMap::new(), "application/json", &(name, got))
            }
        };
        let svc = std::sync::Arc::new(());
        let r = Router::new();
        let r = add_route(
            r,
            "/{className}={id}",
            http::Method::GET,
            svc.clone(),
            h("mixed"),
        );
        let r = add_route(r, "/{first}", http::Method::POST, svc, h("plain"));
        let call = |m: &str, uri: &str| {
            let r = r.clone();
            let req = http::Request::builder()
                .method(m)
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            async move {
                let resp = r.oneshot(req).await.unwrap();
                let status = resp.status().as_u16();
                let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
                    .await
                    .unwrap();
                (
                    status,
                    serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                )
            }
        };
        let (st, v) = call("GET", "/ManagedElement=1").await;
        assert_eq!(st, 200);
        assert_eq!(
            v,
            serde_json::json!(["mixed", [["className", "ManagedElement"], ["id", "1"]]])
        );
        let (st, v) = call("POST", "/anything").await;
        assert_eq!(st, 200);
        assert_eq!(v, serde_json::json!(["plain", [["first", "anything"]]]));
        let (st, v) = call("GET", "/no-equals").await;
        assert_eq!(st, 404);
        assert_eq!(v["status"], 404);
    }
    #[tokio::test]
    async fn the_service_root_answers_with_and_without_the_trailing_slash() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, req: crate::serve::Incoming| async move {
            crate::serve::json_reply(200, HeaderMap::new(), "application/json", &req.query)
        };
        let root = add_route(
            Router::new(),
            "/",
            http::Method::GET,
            std::sync::Arc::new(()),
            h,
        );
        let app = nest_base(root, "/svc/v1", true);
        for (uri, query) in [
            ("/svc/v1", "null"),
            ("/svc/v1/", "null"),
            ("/svc/v1/?a=1", "\"a=1\""),
        ] {
            let req = http::Request::builder()
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), 200, "{uri}");
            let body = axum::body::to_bytes(resp.into_body(), 1 << 10)
                .await
                .unwrap();
            assert_eq!(String::from_utf8_lossy(&body), query, "{uri}");
        }
        // a path under the root that nobody serves is still a 404
        let req = http::Request::builder()
            .uri("/svc/v1/other")
            .body(Body::empty())
            .unwrap();
        assert_eq!(app.oneshot(req).await.unwrap().status(), 404);
    }

    #[tokio::test]
    async fn services_that_share_a_base_path_can_be_merged() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, _req: crate::serve::Incoming| async move {
            crate::serve::empty_reply(204, HeaderMap::new())
        };
        let service = |path: &str| {
            nest_base(
                add_route(
                    Router::new(),
                    path,
                    http::Method::GET,
                    std::sync::Arc::new(()),
                    h,
                ),
                "/nudr-dr/v2",
                false,
            )
        };
        // axum panics at `merge` when both routers answer the same extra path
        let app = service("/a").merge(service("/b"));
        for (path, status) in [
            ("/nudr-dr/v2/a", 204),
            ("/nudr-dr/v2/b", 204),
            ("/nudr-dr/v2/c", 404),
        ] {
            let req = http::Request::builder()
                .uri(path)
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                app.clone().oneshot(req).await.unwrap().status(),
                status,
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn unrouted_paths_and_methods_are_answered_with_a_problem() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, _req: crate::serve::Incoming| async move {
            crate::serve::json_reply(200, HeaderMap::new(), "application/json", &1)
        };
        let root = add_route(
            Router::new(),
            "/x",
            http::Method::GET,
            std::sync::Arc::new(()),
            h,
        );
        for (app, prefix) in [
            (nest_base(root.clone(), "/svc/v1", false), "/svc/v1"),
            (nest_base(root.clone(), "", false), ""),
            (with_problem_errors(root), ""),
        ] {
            for (method, path, status) in [
                ("GET", format!("{prefix}/x"), 200),
                ("GET", format!("{prefix}/nothing"), 404),
                ("POST", format!("{prefix}/x"), 405),
                ("GET", "/outside/the/base".to_string(), 404),
            ] {
                let req = http::Request::builder()
                    .method(method)
                    .uri(&path)
                    .body(Body::empty())
                    .unwrap();
                let resp = app.clone().oneshot(req).await.unwrap();
                assert_eq!(resp.status(), status, "{method} {path}");
                if status == 200 {
                    continue;
                }
                assert_eq!(
                    resp.headers()[CONTENT_TYPE],
                    APPLICATION_PROBLEM_JSON,
                    "{path}"
                );
                if status == 405 {
                    assert_eq!(resp.headers()[http::header::ALLOW], "GET,HEAD", "{path}");
                }
                let body = axum::body::to_bytes(resp.into_body(), 1 << 10)
                    .await
                    .unwrap();
                let p: GenericProblem = serde_json::from_slice(&body).unwrap();
                assert_eq!(p.status, Some(status), "{path}");
            }
        }
    }

    #[tokio::test]
    async fn path_values_are_decoded_once_and_a_slash_stays_inside_its_segment() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, req: crate::serve::Incoming| async move {
            crate::serve::json_reply(200, HeaderMap::new(), "application/json", &req.path_params)
        };
        let app = add_route(
            Router::new(),
            "/ue/{id}/n1",
            http::Method::GET,
            std::sync::Arc::new(()),
            h,
        );
        for (uri, id) in [
            ("/ue/imsi-001010000000001/n1", "imsi-001010000000001"),
            ("/ue/nai-a%2Fb%40c.example/n1", "nai-a/b@c.example"),
            ("/ue/a%20b%2Bc/n1", "a b+c"),
            // a percent sign that was itself escaped is one `%`, not decoded again
            ("/ue/100%25%2F1/n1", "100%/1"),
            ("/ue/%E2%82%AC/n1", "\u{20ac}"),
        ] {
            let req = http::Request::builder()
                .uri(uri)
                .body(Body::empty())
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), 200, "{uri}");
            let body = axum::body::to_bytes(resp.into_body(), 1 << 10)
                .await
                .unwrap();
            let got: std::collections::HashMap<String, String> =
                serde_json::from_slice(&body).unwrap();
            assert_eq!(got["id"], id, "{uri}");
        }
    }

    #[tokio::test]
    async fn a_services_own_bare_404_with_a_body_is_left_alone() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, _req: crate::serve::Incoming| async move {
            crate::client::Response {
                status: StatusCode::NOT_FOUND,
                headers: HeaderMap::new(),
                body: Bytes::from_static(b"gone"),
            }
        };
        let app = nest_base(
            add_route(
                Router::new(),
                "/x",
                http::Method::GET,
                std::sync::Arc::new(()),
                h,
            ),
            "/svc",
            false,
        );
        let req = http::Request::builder()
            .uri("/svc/x")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 404);
        assert!(!resp.headers().contains_key(CONTENT_TYPE));
        let body = axum::body::to_bytes(resp.into_body(), 1 << 10)
            .await
            .unwrap();
        assert_eq!(&body[..], b"gone");
    }

    #[tokio::test]
    async fn a_path_value_that_is_not_utf8_is_a_problem_naming_no_internals() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, _req: crate::serve::Incoming| async move {
            crate::serve::json_reply(200, HeaderMap::new(), "application/json", &1)
        };
        let app = add_route(
            Router::new(),
            "/ue/{id}/n1",
            http::Method::GET,
            std::sync::Arc::new(()),
            h,
        );
        let req = http::Request::builder()
            .uri("/ue/%FF/n1")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 400);
        assert_eq!(resp.headers()[CONTENT_TYPE], APPLICATION_PROBLEM_JSON);
        let body = axum::body::to_bytes(resp.into_body(), 1 << 10)
            .await
            .unwrap();
        assert!(!String::from_utf8_lossy(&body).contains("sbi_seg"));
    }

    #[tokio::test]
    async fn a_gzip_request_body_reaches_the_service_as_plain_bytes() {
        use std::io::Write;
        use tower::ServiceExt;
        // the handler answers with what it was given: the body and whether a Content-Encoding is left
        let h = |_s: std::sync::Arc<()>, req: crate::serve::Incoming| async move {
            let left = req.headers.contains_key(CONTENT_ENCODING);
            crate::serve::json_reply(
                200,
                HeaderMap::new(),
                "application/json",
                &(String::from_utf8_lossy(&req.body).to_string(), left),
            )
        };
        let r = add_route(
            Router::new(),
            "/x",
            http::Method::POST,
            std::sync::Arc::new(()),
            h,
        );
        let gz = |data: &[u8]| {
            let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(data).unwrap();
            e.finish().unwrap()
        };
        let send = |encoding: &'static str, body: Vec<u8>| {
            let r = r.clone();
            async move {
                let resp = r
                    .oneshot(
                        http::Request::builder()
                            .method("POST")
                            .uri("/x")
                            .header("content-encoding", encoding)
                            .body(Body::from(body))
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                let status = resp.status().as_u16();
                let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
                    .await
                    .unwrap();
                (status, String::from_utf8_lossy(&body).to_string())
            }
        };
        let (status, body) = send("gzip", gz(br#"{"a":1}"#)).await;
        assert_eq!(status, 200);
        assert_eq!(body, r#"["{\"a\":1}",false]"#);
        // a coding we cannot undo is 415, damaged data 400, a compressed body that expands past the limit 413
        assert_eq!(send("br", b"x".to_vec()).await.0, 415);
        assert_eq!(send("gzip", b"not gzip".to_vec()).await.0, 400);
        let rl = r.clone().layer(axum::Extension(BodyLimit(1 << 10)));
        let resp = rl
            .oneshot(
                http::Request::builder()
                    .method("POST")
                    .uri("/x")
                    .header("content-encoding", "gzip")
                    .body(Body::from(gz(&vec![b'a'; 1 << 20])))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), 413);
    }

    #[tokio::test]
    async fn an_oversized_body_is_refused_with_a_problem() {
        use tower::ServiceExt;
        let h = |_s: std::sync::Arc<()>, req: crate::serve::Incoming| async move {
            crate::serve::json_reply(200, HeaderMap::new(), "application/json", &req.body.len())
        };
        let r = add_route(
            Router::new(),
            "/x",
            http::Method::POST,
            std::sync::Arc::new(()),
            h,
        );
        let req = http::Request::builder()
            .method("POST")
            .uri("/x")
            .body(Body::from(vec![b'a'; 3 << 20]))
            .unwrap();
        let resp = r.clone().oneshot(req).await.unwrap();
        // over axum's own 2 MiB default, under ours: the service sees it
        assert_eq!(resp.status(), 200);
        let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&body), (3usize << 20).to_string());

        // over the configured limit: a problem, and the service is not called
        let r = r.layer(axum::Extension(BodyLimit(1 << 10)));
        let req = http::Request::builder()
            .method("POST")
            .uri("/x")
            .body(Body::from(vec![b'a'; 2 << 10]))
            .unwrap();
        let resp = r.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 413);
        assert_eq!(resp.headers()[CONTENT_TYPE], APPLICATION_PROBLEM_JSON);
        let body = axum::body::to_bytes(resp.into_body(), 1 << 20)
            .await
            .unwrap();
        let p: GenericProblem = serde_json::from_slice(&body).unwrap();
        assert_eq!(p.status, Some(413));
    }
}
