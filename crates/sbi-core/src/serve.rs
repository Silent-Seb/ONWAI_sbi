//! Provider side, framework-agnostic: parsing of an incoming request into typed values and building of
//! outgoing replies. Generated server code (`<module>::server`) is written against this module; only the
//! thin [`crate::server`] glue (feature `axum`) knows about a concrete HTTP framework.

use std::collections::HashMap;

use bytes::Bytes;
use http::header::CONTENT_TYPE;
use http::{HeaderMap, HeaderName, HeaderValue};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::client::{ProblemReply, Response};
use crate::headers::{self, APPLICATION_JSON, APPLICATION_PROBLEM_JSON, MediaKind, media_kind};
use crate::multipart_related::{MultipartRelated, new_boundary};
use crate::problem::GenericProblem;

/// What a handler produces: the same shape the client side sees.
pub type Outgoing = Response;

/// A received request, after routing.
#[derive(Clone, Default)]
pub struct Incoming {
    /// Values of the path template's `{placeholders}`, percent-decoded.
    pub path_params: HashMap<String, String>,
    /// Raw query string (without `?`).
    pub query: Option<String>,
    pub headers: HeaderMap,
    pub body: Bytes,
}

// not derived: the request has the caller's `Authorization` header, a query token and a body
impl std::fmt::Debug for Incoming {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let query = self.query.as_ref().map(|q| format!("?{q}"));
        f.debug_struct("Incoming")
            .field("path_params", &self.path_params)
            .field("query", &query.as_deref().map(crate::redact::Url))
            .field("headers", &crate::redact::Headers(&self.headers))
            .field("body", &crate::redact::Body(&self.body))
            .finish()
    }
}

type Parsed<T> = Result<T, GenericProblem>;

/// Parses a parameter written as text: a string value first (`"internet"`, enum names), then as JSON
/// text (numbers, booleans, objects).
pub fn parse_scalar<T: DeserializeOwned>(raw: &str) -> Result<T, serde_json::Error> {
    serde_json::from_value(serde_json::Value::String(raw.to_string()))
        .or_else(|_| serde_json::from_str(raw))
}

fn bad(name: &str, what: &str, e: impl std::fmt::Display) -> GenericProblem {
    GenericProblem::bad_request(format!("{what} `{name}`: {e}"))
}

impl Incoming {
    /// A path parameter.
    pub fn path<T: DeserializeOwned>(&self, name: &str) -> Parsed<T> {
        let raw = self
            .path_params
            .get(name)
            .ok_or_else(|| bad(name, "path parameter", "missing"))?;
        parse_scalar(raw).map_err(|e| bad(name, "path parameter", e))
    }

    /// A path parameter whose schema is an array (`style: simple`): `AM,SMF_SEL` → `[AM, SMF_SEL]`.
    pub fn path_csv<T: DeserializeOwned>(&self, name: &str) -> Parsed<Vec<T>> {
        let raw = self
            .path_params
            .get(name)
            .ok_or_else(|| bad(name, "path parameter", "missing"))?;
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        raw.split(',')
            .map(|p| parse_scalar(p).map_err(|e| bad(name, "path parameter", e)))
            .collect()
    }

    pub fn query(&self) -> QueryParams {
        QueryParams::parse(self.query.as_deref())
    }

    /// An optional header (name case-insensitive).
    pub fn header<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<T>> {
        let Some(v) = self.headers.get(name) else {
            return Ok(None);
        };
        let raw = v.to_str().map_err(|e| bad(name, "header", e))?;
        parse_scalar(raw)
            .map(Some)
            .map_err(|e| bad(name, "header", e))
    }

    /// Header declared with `content: application/json`: the value is JSON text.
    pub fn header_json<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<T>> {
        let Some(v) = self.headers.get(name) else {
            return Ok(None);
        };
        let raw = v.to_str().map_err(|e| bad(name, "header", e))?;
        serde_json::from_str(raw)
            .map(Some)
            .map_err(|e| bad(name, "header", e))
    }

    pub fn require_header_json<T: DeserializeOwned>(&self, name: &str) -> Parsed<T> {
        self.header_json(name)?
            .ok_or_else(|| bad(name, "header", "missing"))
    }

    pub fn require_header<T: DeserializeOwned>(&self, name: &str) -> Parsed<T> {
        self.header(name)?
            .ok_or_else(|| bad(name, "header", "missing"))
    }

    /// Media class of the request body, if a `Content-Type` was sent.
    pub fn media_kind(&self) -> Option<MediaKind> {
        self.headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(media_kind)
    }

    pub fn has_body(&self) -> bool {
        !self.body.is_empty()
    }

    /// The body as JSON (`application/json`, `+json`, JSON Patch, merge patch).
    pub fn json<T: DeserializeOwned>(&self) -> Parsed<T> {
        match self.media_kind() {
            Some(
                MediaKind::Json | MediaKind::JsonPatch | MediaKind::MergePatch | MediaKind::Problem,
            ) => {}
            other => {
                return Err(GenericProblem::unsupported_media_type(format!(
                    "expected a JSON body, got {other:?}"
                )));
            }
        }
        serde_json::from_slice(&self.body)
            .map_err(|e| GenericProblem::bad_request(format!("invalid JSON body: {e}")))
    }

    /// The body as an `application/x-www-form-urlencoded` form; `fields` says how each property is written.
    pub fn form<T: DeserializeOwned>(&self, fields: &[crate::form::Field]) -> Parsed<T> {
        match self.media_kind() {
            Some(MediaKind::Form) => {}
            other => {
                return Err(GenericProblem::unsupported_media_type(format!(
                    "expected a form body, got {other:?}"
                )));
            }
        }
        crate::form::decode(&self.body, fields).map_err(GenericProblem::bad_request)
    }

    /// The body as `multipart/related` (or `mixed` / `parallel`).
    pub fn multipart(&self) -> Parsed<MultipartRelated> {
        let ct = self
            .headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| GenericProblem::unsupported_media_type("missing Content-Type"))?;
        MultipartRelated::decode(ct, &self.body)
            .map_err(|e| GenericProblem::bad_request(e.to_string()))
    }

    /// The raw body.
    pub fn bytes(&self) -> Vec<u8> {
        self.body.to_vec()
    }
}

/// Decoded query string. Repeated names keep their order.
#[derive(Clone, Default)]
pub struct QueryParams(Vec<(String, String)>);

// not derived: a value can be a callback token
impl std::fmt::Debug for QueryParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut m = f.debug_map();
        for (k, _) in &self.0 {
            m.entry(k, &crate::redact::Redacted);
        }
        m.finish()
    }
}

impl QueryParams {
    pub fn parse(query: Option<&str>) -> Self {
        // `+` is a space in the query strings most HTTP stacks produce (Go `url.Values`, Python `requests`,
        // HTML forms) and in what most servers read; a plus that means a plus arrives as `%2B`, as our own
        // client sends it
        let decode = |s: &str| {
            percent_encoding::percent_decode_str(&s.replace('+', " "))
                .decode_utf8_lossy()
                .into_owned()
        };
        QueryParams(
            query
                .unwrap_or("")
                .split('&')
                .filter(|p| !p.is_empty())
                .map(|p| match p.split_once('=') {
                    Some((k, v)) => (decode(k), decode(v)),
                    None => (decode(p), String::new()),
                })
                .collect(),
        )
    }

    /// Every `(name, value)` pair, decoded, in the order received.
    pub fn pairs(&self) -> &[(String, String)] {
        &self.0
    }

    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.0
            .iter()
            .filter(move |(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// First value of `name`, parsed.
    pub fn get<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<T>> {
        match self.all(name).next() {
            None => Ok(None),
            Some(raw) => parse_scalar(raw)
                .map(Some)
                .map_err(|e| bad(name, "query parameter", e)),
        }
    }

    pub fn require<T: DeserializeOwned>(&self, name: &str) -> Parsed<T> {
        self.get(name)?
            .ok_or_else(|| bad(name, "query parameter", "missing"))
    }

    /// Parameter declared with `content: application/json`: the value is JSON text.
    pub fn get_json<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<T>> {
        match self.all(name).next() {
            None => Ok(None),
            Some(raw) => serde_json::from_str(raw)
                .map(Some)
                .map_err(|e| bad(name, "query parameter", e)),
        }
    }

    pub fn require_json<T: DeserializeOwned>(&self, name: &str) -> Parsed<T> {
        self.get_json(name)?
            .ok_or_else(|| bad(name, "query parameter", "missing"))
    }

    /// `?a=1&a=2` → `[1, 2]`; `None` when the parameter is absent.
    pub fn get_exploded<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<Vec<T>>> {
        let values: Vec<&str> = self.all(name).collect();
        if values.is_empty() {
            return Ok(None);
        }
        values
            .into_iter()
            .map(|raw| parse_scalar(raw).map_err(|e| bad(name, "query parameter", e)))
            .collect::<Result<Vec<T>, _>>()
            .map(Some)
    }

    pub fn require_exploded<T: DeserializeOwned>(&self, name: &str) -> Parsed<Vec<T>> {
        self.get_exploded(name)?
            .ok_or_else(|| bad(name, "query parameter", "missing"))
    }

    /// `?a=1,2` → `[1, 2]`; `None` when the parameter is absent.
    pub fn get_csv<T: DeserializeOwned>(&self, name: &str) -> Parsed<Option<Vec<T>>> {
        let Some(raw) = self.all(name).next() else {
            return Ok(None);
        };
        if raw.is_empty() {
            return Ok(Some(Vec::new()));
        }
        raw.split(',')
            .map(|p| parse_scalar(p).map_err(|e| bad(name, "query parameter", e)))
            .collect::<Result<Vec<T>, _>>()
            .map(Some)
    }

    pub fn require_csv<T: DeserializeOwned>(&self, name: &str) -> Parsed<Vec<T>> {
        self.get_csv(name)?
            .ok_or_else(|| bad(name, "query parameter", "missing"))
    }
}

// ---- replies

fn reply(status: u16, mut headers: HeaderMap, content_type: Option<&str>, body: Bytes) -> Outgoing {
    if let Some(ct) = content_type.and_then(|c| HeaderValue::from_str(c).ok()) {
        headers.insert(CONTENT_TYPE, ct);
    }
    Response {
        status: http::StatusCode::from_u16(status)
            .unwrap_or(http::StatusCode::INTERNAL_SERVER_ERROR),
        headers,
        body,
    }
}

pub fn empty_reply(status: u16, headers: HeaderMap) -> Outgoing {
    reply(status, headers, None, Bytes::new())
}

/// JSON reply; a serialisation failure becomes a `500` problem.
pub fn json_reply<T: Serialize + ?Sized>(
    status: u16,
    headers: HeaderMap,
    content_type: &str,
    body: &T,
) -> Outgoing {
    match serde_json::to_vec(body) {
        Ok(b) => reply(status, headers, Some(content_type), Bytes::from(b)),
        Err(e) => problem_reply(GenericProblem::internal(format!(
            "response serialisation failed: {e}"
        ))),
    }
}

pub fn bytes_reply(status: u16, headers: HeaderMap, content_type: &str, body: Vec<u8>) -> Outgoing {
    reply(status, headers, Some(content_type), Bytes::from(body))
}

pub fn multipart_reply(status: u16, headers: HeaderMap, message: &MultipartRelated) -> Outgoing {
    multipart_reply_as("related", status, headers, message)
}

/// `multipart/<subtype>` reply (`related`, `mixed` or `parallel`).
pub fn multipart_reply_as(
    subtype: &str,
    status: u16,
    headers: HeaderMap,
    message: &MultipartRelated,
) -> Outgoing {
    match message.encode_as(subtype, &new_boundary()) {
        Ok((ct, body)) => reply(status, headers, Some(&ct), body),
        Err(e) => problem_reply(GenericProblem::internal(e.to_string())),
    }
}

/// A runtime-generated error (`GenericProblem` carries its own status).
pub fn problem_reply(p: GenericProblem) -> Outgoing {
    let status = p.status.unwrap_or(500);
    json_reply(status, HeaderMap::new(), APPLICATION_PROBLEM_JSON, &p)
}

/// An error status chosen by the handler: serialises the typed `ProblemDetails` when present, otherwise
/// replays the raw body.
pub fn problem_outgoing<P: Serialize>(p: ProblemReply<P>) -> Outgoing {
    match p.details {
        Some(d) => json_reply(p.status.as_u16(), p.headers, APPLICATION_PROBLEM_JSON, &d),
        None => Response {
            status: p.status,
            headers: p.headers,
            body: p.body,
        },
    }
}

/// Default for trait methods the implementer did not override.
pub fn not_implemented(operation: &str) -> Outgoing {
    problem_reply(GenericProblem::not_implemented(operation))
}

/// Header map from `(name, value)` pairs (tests and handlers).
pub fn headers_of<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> HeaderMap {
    let mut h = HeaderMap::new();
    for (k, v) in pairs {
        if let (Ok(k), Ok(v)) = (
            HeaderName::from_bytes(k.as_bytes()),
            HeaderValue::from_str(v),
        ) {
            h.insert(k, v);
        }
    }
    h
}

/// Decides whether a request may proceed for the OAuth2 scopes an operation accepts.
///
/// The specs list, per operation, *alternatives* (any one suffices); each alternative is a set of scopes
/// the access token must carry. Alternatives with no scope (`security: [{}]` — OAuth2 is optional in
/// 3GPP) are not passed here: a deployment that does not enforce OAuth2 uses [`AllowAll`]. Validating
/// the token is deployment-specific (JWT keys, NRF), hence a hook.
pub trait ScopeAuthorizer: Send + Sync + 'static {
    fn authorize(
        &self,
        request_headers: &HeaderMap,
        alternatives: &[&[&str]],
    ) -> Result<(), GenericProblem>;
}

/// Accepts every request (OAuth2 not enforced).
#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAll;

impl ScopeAuthorizer for AllowAll {
    fn authorize(&self, _: &HeaderMap, _: &[&[&str]]) -> Result<(), GenericProblem> {
        Ok(())
    }
}

/// A service plus its authorizer: the state of a generated router.
#[derive(Debug)]
pub struct Guarded<S, A> {
    pub service: std::sync::Arc<S>,
    pub authorizer: A,
}

/// `application/json` constant re-exported for generated code.
pub const JSON: &str = APPLICATION_JSON;

#[doc(hidden)]
pub use headers::MediaKind as Kind;

#[cfg(test)]
mod tests {
    use super::*;

    fn incoming(query: &str, headers: &[(&str, &str)], body: &str) -> Incoming {
        Incoming {
            path_params: HashMap::from([
                ("id".to_string(), "42".to_string()),
                ("name".to_string(), "a b".to_string()),
                ("ids".to_string(), "AM,SMF_SEL".to_string()),
            ]),
            query: Some(query.to_string()),
            headers: headers_of(headers.iter().copied()),
            body: Bytes::from(body.to_string()),
        }
    }

    #[test]
    fn scalars_parse_as_strings_then_json() {
        assert_eq!(parse_scalar::<String>("internet").unwrap(), "internet");
        assert_eq!(parse_scalar::<i64>("42").unwrap(), 42);
        assert!(parse_scalar::<bool>("true").unwrap());
        // quoted strings keep their quotes (ETags!); JSON-valued parameters use the *_json accessors
        assert_eq!(parse_scalar::<String>("\"tag\"").unwrap(), "\"tag\"");
        assert!(
            parse_scalar::<serde_json::Value>(r#"{"a":1}"#)
                .unwrap()
                .is_string()
        );
        assert!(parse_scalar::<i64>("x").is_err());
    }

    #[test]
    fn a_plus_in_a_query_is_a_space_and_an_escaped_plus_is_a_plus() {
        let r = incoming("a=b+c&p=%2B49&j=%7B%22mcc%22%3A+%22001%22%7D", &[], "");
        let q = r.query();
        assert_eq!(q.get::<String>("a").unwrap().unwrap(), "b c");
        assert_eq!(q.get::<String>("p").unwrap().unwrap(), "+49");
        let j: serde_json::Value = q.get_json("j").unwrap().unwrap();
        assert_eq!(j["mcc"], "001");
    }

    #[test]
    fn path_header_and_query_params() {
        let r = incoming(
            "limit=5&tags=a,b&ids=1&ids=2&q=x%20y&flag",
            &[("If-Match", "\"tag\"")],
            "",
        );
        assert_eq!(r.path::<i64>("id").unwrap(), 42);
        assert_eq!(r.path::<String>("name").unwrap(), "a b");
        assert_eq!(r.path::<String>("nope").unwrap_err().status, Some(400));
        assert_eq!(
            r.path_csv::<String>("ids").unwrap(),
            vec!["AM".to_string(), "SMF_SEL".to_string()]
        );
        assert_eq!(
            r.path_csv::<String>("name").unwrap(),
            vec!["a b".to_string()]
        );
        assert!(r.path_csv::<i64>("ids").is_err());
        let q = r.query();
        assert_eq!(q.get::<i64>("limit").unwrap(), Some(5));
        assert_eq!(q.get::<i64>("absent").unwrap(), None);
        assert_eq!(q.require::<String>("q").unwrap(), "x y");
        assert_eq!(
            q.get_csv::<String>("tags").unwrap(),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(q.get_exploded::<i64>("ids").unwrap(), Some(vec![1, 2]));
        assert!(q.require::<i64>("absent").is_err());
        let j = incoming("filter=%7B%22a%22%3A1%7D", &[("x-json", r#"{"b":2}"#)], "");
        assert_eq!(
            j.query()
                .get_json::<serde_json::Value>("filter")
                .unwrap()
                .unwrap()["a"],
            1
        );
        assert_eq!(
            j.header_json::<serde_json::Value>("x-json")
                .unwrap()
                .unwrap()["b"],
            2
        );
        assert!(
            j.query()
                .require_json::<serde_json::Value>("absent")
                .is_err()
        );
        assert!(
            q.get::<i64>("q").is_err(),
            "wrong type is a 400, not a panic"
        );
        assert_eq!(
            r.header::<String>("if-match").unwrap().as_deref(),
            Some("\"tag\"")
        );
        assert!(r.require_header::<String>("x-missing").is_err());
    }

    #[test]
    fn bodies() {
        let r = incoming("", &[("content-type", "application/json")], r#"{"a":1}"#);
        assert_eq!(r.json::<serde_json::Value>().unwrap()["a"], 1);
        assert_eq!(r.media_kind(), Some(MediaKind::Json));
        let r = incoming("", &[("content-type", "text/plain")], "x");
        assert_eq!(r.json::<serde_json::Value>().unwrap_err().status, Some(415));
        let r = incoming("", &[("content-type", "application/json")], "{");
        assert_eq!(r.json::<serde_json::Value>().unwrap_err().status, Some(400));
        assert!(!incoming("", &[], "").has_body());
    }

    #[test]
    fn allow_all_and_custom_authorizers() {
        struct NeedsBearer;
        impl ScopeAuthorizer for NeedsBearer {
            fn authorize(&self, h: &HeaderMap, alts: &[&[&str]]) -> Result<(), GenericProblem> {
                if alts.is_empty() || h.contains_key("authorization") {
                    Ok(())
                } else {
                    Err(GenericProblem::new(401, "Unauthorized").cause("NO_TOKEN"))
                }
            }
        }
        let none = HeaderMap::new();
        assert!(AllowAll.authorize(&none, &[&["nnrf-nfm"]]).is_ok());
        assert_eq!(
            NeedsBearer
                .authorize(&none, &[&["nnrf-nfm"]])
                .unwrap_err()
                .status,
            Some(401)
        );
        assert!(
            NeedsBearer
                .authorize(&headers_of([("authorization", "Bearer x")]), &[&["a"]])
                .is_ok()
        );
    }

    #[test]
    fn replies() {
        let r = json_reply(
            201,
            headers_of([("location", "/x")]),
            "application/json",
            &serde_json::json!({"a": 1}),
        );
        assert_eq!(r.status.as_u16(), 201);
        assert_eq!(r.headers["location"], "/x");
        assert_eq!(r.headers[CONTENT_TYPE], "application/json");
        let p = not_implemented("Foo");
        assert_eq!(p.status.as_u16(), 501);
        assert_eq!(p.headers[CONTENT_TYPE], APPLICATION_PROBLEM_JSON);
        let e = empty_reply(204, HeaderMap::new());
        assert!(e.body.is_empty() && e.headers.get(CONTENT_TYPE).is_none());
        let pr = problem_outgoing(ProblemReply {
            status: http::StatusCode::NOT_FOUND,
            headers: HeaderMap::new(),
            details: Some(serde_json::json!({"cause": "X"})),
            body: Bytes::new(),
        });
        assert_eq!(pr.status.as_u16(), 404);
        assert_eq!(pr.headers[CONTENT_TYPE], APPLICATION_PROBLEM_JSON);
    }
}
