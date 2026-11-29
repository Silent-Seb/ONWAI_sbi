//! Error type shared by generated clients and servers.

use bytes::Bytes;

/// Errors raised by the SBI runtime (not by the remote NF: an HTTP error status carrying a
/// `ProblemDetails` body is a *response*, modelled by each operation's generated response enum).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The HTTP exchange itself failed (connect, TLS, timeout, protocol).
    #[error("transport error: {0}")]
    Transport(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// A response body is larger than the transport accepts (a peer that never stops sending would
    /// otherwise fill the memory); see `ReqwestTransport::with_max_response_body`.
    #[error("the response body is over the limit of {limit} bytes")]
    ResponseTooLarge { limit: usize },
    /// A URL could not be built or parsed.
    #[error("invalid URL: {0}")]
    Url(String),
    /// A request body could not be serialised.
    #[error("failed to encode request body: {0}")]
    Encode(#[source] serde_json::Error),
    /// A response body could not be deserialised into the expected type.
    #[error("failed to decode response body (HTTP {status}): {source}")]
    Decode {
        status: u16,
        #[source]
        source: serde_json::Error,
    },
    /// A `multipart/related` message was malformed.
    #[error("malformed multipart/related message: {0}")]
    Multipart(String),
    /// A form body (`application/x-www-form-urlencoded`) could not be built.
    #[error("invalid form body: {0}")]
    Form(String),
    /// A response body carries a `Content-Encoding` that could not be undone.
    #[error("cannot decode the response body: {0}")]
    ContentEncoding(#[from] crate::encoding::DecodeError),
    /// The token provider failed to obtain an access token.
    #[error("authorization error: {0}")]
    Auth(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The server answered with a status the operation does not declare.
    #[error("unexpected HTTP status {status}")]
    UnexpectedStatus { status: u16, body: Bytes },
    /// The server answered with a content type the operation does not declare.
    #[error("unexpected content type {0:?}")]
    UnexpectedContentType(Option<String>),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
