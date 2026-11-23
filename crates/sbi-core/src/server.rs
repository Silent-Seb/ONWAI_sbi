//! Server-side helpers for generated axum routers (feature `axum`).
//!
//! Generated code owns routing and per-operation extraction; this module supplies the pieces they share:
//! problem responses, JSON body decoding with SBI-appropriate errors, and the OAuth2 scope hook.

use axum::body::Body;
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use http::header::CONTENT_TYPE;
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

/// Decides whether a request may proceed for the scopes an operation requires.
///
/// The specs list, per operation, the OAuth2 scopes that grant access (any one of the listed
/// alternatives suffices); validating the token itself is deployment-specific, so it is a hook.
pub trait ScopeAuthorizer: Send + Sync {
    fn authorize(
        &self,
        request_headers: &HeaderMap,
        any_of_scopes: &[&str],
    ) -> Result<(), ProblemResponse>;
}

/// Accepts every request (OAuth2 disabled).
#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAll;

impl ScopeAuthorizer for AllowAll {
    fn authorize(&self, _: &HeaderMap, _: &[&str]) -> Result<(), ProblemResponse> {
        Ok(())
    }
}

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
    use axum::extract::{RawPathParams, RawQuery};
    let filter =
        method_filter(&method).unwrap_or_else(|| panic!("unsupported HTTP method {method}"));
    let on_request =
        move |params: RawPathParams, RawQuery(query): RawQuery, headers: HeaderMap, body: Bytes| {
            let (service, handler) = (service.clone(), handler.clone());
            let incoming = crate::serve::Incoming {
                path_params: params
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                query,
                headers,
                body,
            };
            async move { into_axum(handler(service, incoming).await) }
        };
    router.route(path, axum::routing::on(filter, on_request))
}

/// Nests `router` under the service's base path (`/namf-comm/v1`); an empty base path leaves it as is.
pub fn nest_base(router: Router, base_path: &str) -> Router {
    if base_path.is_empty() || base_path == "/" {
        router
    } else {
        Router::new().nest(base_path, router)
    }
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
    fn allow_all_allows() {
        assert!(AllowAll.authorize(&HeaderMap::new(), &["x"]).is_ok());
    }
}
