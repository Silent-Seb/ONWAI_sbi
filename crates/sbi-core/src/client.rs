//! Client side: [`Request`]/[`Response`], the [`Transport`] seam and [`SbiClient`].
//!
//! Generated per-service clients hold an [`SbiClient`] and build a [`Request`] per operation. Keeping the
//! HTTP stack behind [`Transport`] lets tests (and other stacks) replace it; [`ReqwestTransport`]
//! (feature `reqwest`) is the default implementation.

use std::future::Future;

use bytes::Bytes;
use http::header::{AUTHORIZATION, CONTENT_TYPE, HeaderName, HeaderValue, LOCATION};
use http::{HeaderMap, Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::auth::{NoAuth, TokenProvider};
use crate::error::{Error, Result};
use crate::headers::{self, media_essence};
use crate::multipart_related::{MultipartRelated, new_boundary};
use crate::uri::{Query, join_url};

#[derive(Clone)]
pub struct Request {
    pub method: Method,
    /// Absolute URL including the query string.
    pub url: String,
    pub headers: HeaderMap,
    pub body: Option<Bytes>,
}

// not derived: the body can be an access token request and the query a callback token
impl std::fmt::Debug for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("url", &crate::redact::Url(&self.url))
            .field("headers", &crate::redact::Headers(&self.headers))
            .field("body", &self.body.as_ref().map(|b| crate::redact::Body(b)))
            .finish()
    }
}

impl Request {
    pub fn new(method: Method, url: impl Into<String>) -> Self {
        Request {
            method,
            url: url.into(),
            headers: HeaderMap::new(),
            body: None,
        }
    }

    pub fn query(mut self, q: &Query) -> Self {
        q.append_to(&mut self.url);
        self
    }

    pub fn header(mut self, name: HeaderName, value: &str) -> Result<Self> {
        let v = HeaderValue::from_str(value)
            .map_err(|e| Error::Url(format!("invalid header value: {e}")))?;
        self.headers.insert(name, v);
        Ok(self)
    }

    /// Sets a header whose value is rendered like an OpenAPI parameter (`3gpp-Sbi-…`, `content: json`).
    pub fn header_value<T: Serialize + ?Sized>(self, name: HeaderName, value: &T) -> Result<Self> {
        let text = crate::uri::value_to_string(value)?;
        self.header(name, &text)
    }

    /// Like [`Request::header_value`] for headers known only by their spec spelling (`"3gpp-Sbi-Foo"`).
    pub fn header_named<T: Serialize + ?Sized>(self, name: &str, value: &T) -> Result<Self> {
        let n = HeaderName::from_bytes(name.as_bytes())
            .map_err(|e| Error::Url(format!("invalid header name `{name}`: {e}")))?;
        self.header_value(n, value)
    }

    /// Raw body with an explicit content type.
    pub fn body(mut self, content_type: &str, body: impl Into<Bytes>) -> Result<Self> {
        self = self.header(CONTENT_TYPE, content_type)?;
        self.body = Some(body.into());
        Ok(self)
    }

    /// JSON body as `application/json`.
    pub fn json<T: Serialize + ?Sized>(self, value: &T) -> Result<Self> {
        self.json_as(headers::APPLICATION_JSON, value)
    }

    /// An `application/x-www-form-urlencoded` body built from `value`; `fields` says how each property is
    /// written (see [`crate::form`]).
    pub fn form<T: Serialize + ?Sized>(
        self,
        value: &T,
        fields: &[crate::form::Field],
    ) -> Result<Self> {
        let body = crate::form::encode(value, fields)?;
        self.body(headers::APPLICATION_FORM, body.into_bytes())
    }

    /// JSON body with a specific JSON-based content type (e.g. `application/json-patch+json`).
    pub fn json_as<T: Serialize + ?Sized>(self, content_type: &str, value: &T) -> Result<Self> {
        let bytes = serde_json::to_vec(value).map_err(Error::Encode)?;
        self.body(content_type, bytes)
    }

    /// `multipart/related` body with a freshly generated boundary.
    pub fn multipart_related(self, message: &MultipartRelated) -> Result<Self> {
        self.multipart_as("related", message)
    }

    /// `multipart/<subtype>` body (`related`, `mixed` or `parallel`) with a freshly generated boundary.
    pub fn multipart_as(self, subtype: &str, message: &MultipartRelated) -> Result<Self> {
        let (ct, body) = message.encode_as(subtype, &new_boundary())?;
        self.body(&ct, body)
    }
}

#[derive(Clone)]
pub struct Response {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

// not derived: the body can be an access token response
impl std::fmt::Debug for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("headers", &crate::redact::Headers(&self.headers))
            .field("body", &crate::redact::Body(&self.body))
            .finish()
    }
}

impl Response {
    /// Lower-cased media type without parameters, if a `Content-Type` header is present.
    pub fn media_type(&self) -> Option<String> {
        self.headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(media_essence)
    }

    /// Raw `Content-Type` header value.
    pub fn content_type(&self) -> Option<&str> {
        self.headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok())
    }

    /// `Location` header (redirects `307`/`308`, `201 Created`).
    pub fn location(&self) -> Option<&str> {
        self.headers.get(LOCATION).and_then(|v| v.to_str().ok())
    }

    /// Deserialises the body as JSON.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.body).map_err(|source| Error::Decode {
            status: self.status.as_u16(),
            source,
        })
    }

    /// Like [`Response::json`], but an empty body reads as `{}`: for the optional body of a redirect
    /// (`RedirectResponse` has only optional properties), where `Location` carries the answer.
    pub fn json_or_empty<T: DeserializeOwned>(&self) -> Result<T> {
        if self.body.iter().all(u8::is_ascii_whitespace) {
            return serde_json::from_str("{}").map_err(|source| Error::Decode {
                status: self.status.as_u16(),
                source,
            });
        }
        self.json()
    }

    /// Parses the body as `multipart/related` (or `mixed` / `parallel`).
    pub fn multipart_related(&self) -> Result<MultipartRelated> {
        let ct = self
            .content_type()
            .ok_or(Error::UnexpectedContentType(None))?;
        MultipartRelated::decode(ct, &self.body)
    }
}

/// A response carrying a body of type `B` plus its headers (the status is implied by the enum variant
/// that wraps it).
#[derive(Debug, Clone, PartialEq)]
pub struct Reply<B> {
    pub headers: HeaderMap,
    pub body: B,
}

/// An error status (4xx/5xx) without a dedicated variant: the `ProblemDetails` body when the server sent
/// one the generated type could parse, and always the raw response.
#[derive(Clone)]
pub struct ProblemReply<P> {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub details: Option<P>,
    pub body: Bytes,
}

impl<P: std::fmt::Debug> std::fmt::Debug for ProblemReply<P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProblemReply")
            .field("status", &self.status)
            .field("headers", &crate::redact::Headers(&self.headers))
            .field("details", &self.details)
            .field("body", &crate::redact::Body(&self.body))
            .finish()
    }
}

impl Response {
    /// Decodes the body as a `ProblemDetails`-like `P` if the response is JSON; `None` otherwise.
    pub fn problem<P: DeserializeOwned>(self) -> ProblemReply<P> {
        let details = self
            .content_type()
            .filter(|ct| headers::is_json(ct))
            .and_then(|_| serde_json::from_slice(&self.body).ok());
        ProblemReply {
            status: self.status,
            headers: self.headers,
            details,
            body: self.body,
        }
    }
}

/// Executes one HTTP exchange.
pub trait Transport: Send + Sync {
    fn send(&self, request: Request) -> impl Future<Output = Result<Response>> + Send;
}

/// Shared state of a generated service client: where the service lives, how to talk to it, and how to
/// authorise.
#[derive(Debug, Clone)]
pub struct SbiClient<T, A = NoAuth> {
    transport: T,
    auth: A,
    api_root: String,
    /// Values for `{placeholders}` in the service base path (OpenAPI server variables).
    variables: Vec<(String, String)>,
}

impl<T: Transport> SbiClient<T, NoAuth> {
    pub fn new(transport: T, api_root: impl Into<String>) -> Self {
        SbiClient {
            transport,
            auth: NoAuth,
            api_root: api_root.into(),
            variables: Vec::new(),
        }
    }
}

impl<T: Transport, A: TokenProvider> SbiClient<T, A> {
    pub fn with_auth<B: TokenProvider>(self, auth: B) -> SbiClient<T, B> {
        SbiClient {
            transport: self.transport,
            auth,
            api_root: self.api_root,
            variables: self.variables,
        }
    }

    /// Sets a server variable: the value that replaces `{name}` in the service base path. Only a few
    /// services have one (the TS 28 management services: `{MnSVersion}`, `{URI-LDN-first-part}`).
    #[must_use]
    pub fn with_variable(mut self, name: &str, value: impl Into<String>) -> Self {
        let value = value.into();
        match self.variables.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = value,
            None => self.variables.push((name.to_string(), value)),
        }
        self
    }

    pub fn api_root(&self) -> &str {
        &self.api_root
    }

    /// `apiRoot` + service base path + operation path.
    ///
    /// `{placeholders}` in `base_path` are replaced by the values set with [`SbiClient::with_variable`]
    /// (percent-encoded); one that was never set stays as it is, and [`SbiClient::execute`] refuses to
    /// send such a URL.
    pub fn url(&self, base_path: &str, path: &str) -> String {
        let mut base = base_path.to_string();
        for (name, value) in &self.variables {
            base = base.replace(&format!("{{{name}}}"), &crate::uri::encode_component(value));
        }
        join_url(&self.api_root, &base, path)
    }

    /// Adds `Authorization: Bearer …` when the provider yields a token for `scope`, then sends.
    ///
    /// A request that declares `Content-Encoding: gzip` (the `content_encoding` option of the operations that
    /// have one, TS 29.500 clause 6.9) has its body compressed here: the body of a [`Request`] is always the
    /// plain one, so do not compress it yourself.
    pub async fn execute(&self, mut request: Request, scope: &str) -> Result<Response> {
        // path parameters and query values are percent-encoded, so a `{` can only be a server variable
        // of the base path that nobody set
        if let Some(start) = request.url.find('{') {
            let name: String = request.url[start + 1..]
                .chars()
                .take_while(|c| *c != '}')
                .collect();
            return Err(Error::Url(format!(
                "server variable `{name}` of the base path is not set (SbiClient::with_variable)"
            )));
        }
        if let Some(body) = request.body.take() {
            let coding = request
                .headers
                .get(http::header::CONTENT_ENCODING)
                .and_then(|v| v.to_str().ok());
            request.body = Some(crate::encoding::encode_body(coding, body)?);
        }
        if let Some(token) = self.auth.token(scope).await? {
            let mut v = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|e| Error::Auth(Box::new(e)))?;
            // `{:?}` of the request (a logging transport, an error report) then prints `Sensitive`
            v.set_sensitive(true);
            request.headers.insert(AUTHORIZATION, v);
        }
        self.transport.send(request).await
    }

    /// Sends a request to an absolute URI taken from a message body (callback / notification URIs).
    pub async fn execute_to_uri(&self, request: Request, scope: &str) -> Result<Response> {
        self.execute(request, scope).await
    }
}

/// [`Transport`] backed by `reqwest` with rustls. Redirects are *not* followed: `307`/`308` carry
/// meaning in SBI (indirect communication, NF re-selection) and are reported to the caller.
#[cfg(feature = "reqwest")]
#[derive(Debug, Clone)]
pub struct ReqwestTransport {
    client: reqwest::Client,
    max_response_body: usize,
}

#[cfg(feature = "reqwest")]
impl ReqwestTransport {
    /// Connect timeout of [`ReqwestTransport::new`] and [`ReqwestTransport::h2c`].
    pub const DEFAULT_CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);
    /// Timeout for a whole request (connect, send, receive the body) of `new` and `h2c`. reqwest has
    /// none by default, so a peer that stops answering would block the caller for ever.
    pub const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

    /// Largest response body [`ReqwestTransport`] reads (16 MiB, the size the generated routers accept
    /// for a request). A bigger one ends the call with [`Error::ResponseTooLarge`].
    pub const DEFAULT_MAX_RESPONSE_BODY: usize = 16 << 20;

    fn default_builder() -> reqwest::ClientBuilder {
        reqwest::Client::builder()
            .connect_timeout(Self::DEFAULT_CONNECT_TIMEOUT)
            .timeout(Self::DEFAULT_TIMEOUT)
    }

    /// HTTP/2 over TLS (negotiated via ALPN), with [`Self::DEFAULT_TIMEOUT`].
    pub fn new() -> Result<Self> {
        Self::from_builder(Self::default_builder())
    }

    /// HTTP/2 over cleartext TCP ("prior knowledge", h2c), common in lab and service-mesh setups, with
    /// [`Self::DEFAULT_TIMEOUT`].
    pub fn h2c() -> Result<Self> {
        Self::from_builder(Self::default_builder().http2_prior_knowledge())
    }

    /// Uses `builder` as given (only redirects are switched off): no timeout unless it sets one.
    pub fn from_builder(builder: reqwest::ClientBuilder) -> Result<Self> {
        let client = builder
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| Error::Transport(Box::new(e)))?;
        Ok(ReqwestTransport {
            client,
            max_response_body: Self::DEFAULT_MAX_RESPONSE_BODY,
        })
    }

    /// Changes the largest response body read (default [`Self::DEFAULT_MAX_RESPONSE_BODY`]).
    #[must_use]
    pub fn with_max_response_body(mut self, bytes: usize) -> Self {
        self.max_response_body = bytes;
        self
    }
}

#[cfg(feature = "reqwest")]
impl Transport for ReqwestTransport {
    async fn send(&self, request: Request) -> Result<Response> {
        let mut rb = self
            .client
            .request(request.method, &request.url)
            .headers(request.headers);
        if let Some(body) = request.body {
            rb = rb.body(body);
        }
        let mut resp = rb.send().await.map_err(|e| Error::Transport(Box::new(e)))?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let limit = self.max_response_body;
        if resp.content_length().is_some_and(|n| n > limit as u64) {
            return Err(Error::ResponseTooLarge { limit });
        }
        let mut collected = bytes::BytesMut::new();
        while let Some(chunk) = resp
            .chunk()
            .await
            .map_err(|e| Error::Transport(Box::new(e)))?
        {
            if collected.len() + chunk.len() > limit {
                return Err(Error::ResponseTooLarge { limit });
            }
            collected.extend_from_slice(&chunk);
        }
        let mut body = collected.freeze();
        // a producer may compress the answer (`Accept-Encoding: gzip` is a declared header of the operations);
        // the codec reads the plain bytes, and the limit applies to them too
        let mut headers = headers;
        if let Some(ce) = headers
            .get(http::header::CONTENT_ENCODING)
            .and_then(|v| v.to_str().ok())
        {
            body = crate::encoding::decode_body(Some(ce), body, limit).map_err(|e| match e {
                crate::encoding::DecodeError::TooLarge => Error::ResponseTooLarge { limit },
                other => Error::ContentEncoding(other),
            })?;
            headers.remove(http::header::CONTENT_ENCODING);
            headers.remove(http::header::CONTENT_LENGTH);
        }
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::auth::StaticToken;
    use crate::multipart_related::Part;

    /// Records the request and answers with a canned response.
    struct Mock {
        seen: Mutex<Option<Request>>,
        reply: Response,
    }

    impl Transport for &Mock {
        async fn send(&self, request: Request) -> Result<Response> {
            *self.seen.lock().unwrap() = Some(request);
            Ok(self.reply.clone())
        }
    }

    fn mock(status: u16, ct: &str, body: &'static [u8]) -> Mock {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_str(ct).unwrap());
        Mock {
            seen: Mutex::new(None),
            reply: Response {
                status: StatusCode::from_u16(status).unwrap(),
                headers,
                body: Bytes::from_static(body),
            },
        }
    }

    #[tokio::test]
    async fn the_bearer_token_does_not_show_in_debug_output_of_the_request() {
        let m = mock(204, "application/json", b"");
        let client = SbiClient::new(&m, "https://amf.example.com")
            .with_auth(StaticToken("s3cret-token".into()));
        let req = Request::new(Method::GET, client.url("/x", "/y"));
        client.execute(req, "x").await.unwrap();
        let seen = m.seen.lock().unwrap().take().unwrap();
        // the header still carries the token on the wire ...
        assert_eq!(seen.headers[AUTHORIZATION], "Bearer s3cret-token");
        // ... but not in a debug print
        assert!(!format!("{seen:?}").contains("s3cret-token"), "{seen:?}");
    }

    #[tokio::test]
    async fn builds_and_authorises_requests() {
        let m = mock(200, "application/json; charset=utf-8", br#"{"a":1}"#);
        let client =
            SbiClient::new(&m, "https://amf.example.com/").with_auth(StaticToken("tok".into()));
        let mut q = Query::new();
        q.push("k", "v w");
        let req = Request::new(Method::POST, client.url("/namf-comm/v1", "/ue-contexts"))
            .query(&q)
            .json(&serde_json::json!({"x": 1}))
            .unwrap();
        let resp = client.execute(req, "namf-comm").await.unwrap();

        let seen = m.seen.lock().unwrap().take().unwrap();
        assert_eq!(
            seen.url,
            "https://amf.example.com/namf-comm/v1/ue-contexts?k=v%20w"
        );
        assert_eq!(seen.headers[AUTHORIZATION], "Bearer tok");
        assert_eq!(seen.headers[CONTENT_TYPE], "application/json");
        assert_eq!(seen.body.as_deref(), Some(&br#"{"x":1}"#[..]));
        assert_eq!(resp.media_type().as_deref(), Some("application/json"));
        assert_eq!(resp.json::<serde_json::Value>().unwrap()["a"], 1);
    }

    #[tokio::test]
    async fn no_auth_sends_no_authorization_header() {
        let m = mock(204, "application/json", b"");
        let client = SbiClient::new(&m, "http://h");
        client
            .execute(Request::new(Method::GET, "http://h/x"), "s")
            .await
            .unwrap();
        assert!(
            m.seen
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .headers
                .get(AUTHORIZATION)
                .is_none()
        );
    }

    #[test]
    fn multipart_and_decode_errors() {
        let msg = MultipartRelated::new(
            Part::new("application/json", Bytes::from_static(b"{}")).with_id("j"),
        );
        let req = Request::new(Method::PUT, "http://h/x")
            .multipart_related(&msg)
            .unwrap();
        let ct = req.headers[CONTENT_TYPE].to_str().unwrap().to_string();
        assert!(ct.starts_with("multipart/related; boundary="));
        let resp = Response {
            status: StatusCode::OK,
            headers: req.headers.clone(),
            body: req.body.clone().unwrap(),
        };
        assert_eq!(resp.multipart_related().unwrap(), msg);

        let bad = Response {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: Bytes::from_static(b"not json"),
        };
        assert!(matches!(
            bad.json::<serde_json::Value>(),
            Err(Error::Decode { status: 200, .. })
        ));
        assert!(matches!(
            bad.multipart_related(),
            Err(Error::UnexpectedContentType(None))
        ));
    }

    #[tokio::test]
    async fn server_variables_fill_the_base_path_or_stop_the_request() {
        let m = Mock {
            seen: Mutex::new(None),
            reply: Response {
                status: StatusCode::OK,
                headers: HeaderMap::new(),
                body: Bytes::new(),
            },
        };
        let client = SbiClient::new(&m, "http://h");
        let base = "/ProvMnS/{MnSVersion}/{URI-LDN-first-part}";
        // unset: the URL still has the placeholders and the request is refused
        let url = client.url(base, "/ManagedElement=1");
        let err = client
            .execute(Request::new(Method::GET, url), "")
            .await
            .unwrap_err();
        assert!(err.to_string().contains("MnSVersion"), "{err}");
        assert!(m.seen.lock().unwrap().is_none(), "nothing may be sent");
        // set: replaced, values encoded
        let client = client
            .with_variable("MnSVersion", "v1")
            .with_variable("URI-LDN-first-part", "a b");
        assert_eq!(
            client.url(base, "/ManagedElement=1"),
            "http://h/ProvMnS/v1/a%20b/ManagedElement=1"
        );
        let url = client.url(base, "/x");
        client
            .execute(Request::new(Method::GET, url), "")
            .await
            .unwrap();
        assert!(m.seen.lock().unwrap().is_some());
    }
}
