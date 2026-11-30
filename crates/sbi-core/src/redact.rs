//! Keeps secrets out of `{:?}` output. Generated structs with key material or bearer tokens print
//! those fields as [`Redacted`] (`<redacted>`), so logging a message does not leak them. The raw HTTP
//! messages ([`Request`](crate::client::Request), [`Response`](crate::client::Response),
//! [`Incoming`](crate::serve::Incoming)) print through [`Headers`], [`Body`] and [`Url`] for the same reason:
//! their bodies carry access tokens and client assertions, their query strings callback tokens, and a
//! received request has its `Authorization` header.

use http::HeaderMap;

/// Stands in for a secret value in `Debug` output.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Redacted;

impl std::fmt::Debug for Redacted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Headers that carry credentials; their values print as `<redacted>`.
const SECRET_HEADERS: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
    "3gpp-sbi-access-token",
    "3gpp-sbi-client-credentials",
];

/// A header map for `Debug`: every name with its value, except the credentials.
pub struct Headers<'a>(pub &'a HeaderMap);

impl std::fmt::Debug for Headers<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut m = f.debug_map();
        for (name, value) in self.0 {
            if value.is_sensitive() || SECRET_HEADERS.contains(&name.as_str()) {
                m.entry(&name.as_str(), &Redacted);
            } else {
                m.entry(&name.as_str(), &String::from_utf8_lossy(value.as_bytes()));
            }
        }
        m.finish()
    }
}

/// A body for `Debug`: its size, not its content.
pub struct Body<'a>(pub &'a [u8]);

impl std::fmt::Debug for Body<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<{} bytes>", self.0.len())
    }
}

/// A URL for `Debug`: the query keeps its names and loses its values (`?token=<redacted>`).
pub struct Url<'a>(pub &'a str);

impl std::fmt::Debug for Url<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.split_once('?') {
            None => write!(f, "{:?}", self.0),
            Some((path, query)) => {
                let names: Vec<String> = query
                    .split('&')
                    .filter(|p| !p.is_empty())
                    .map(|p| format!("{}=<redacted>", p.split('=').next().unwrap_or("")))
                    .collect();
                write!(f, "\"{path}?{}\"", names.join("&"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_messages_print_without_their_secrets() {
        use crate::client::{Request, Response};
        use crate::serve::Incoming;
        use http::{HeaderMap, HeaderValue, Method, StatusCode};

        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            HeaderValue::from_static("Bearer s3cret-token"),
        );
        headers.insert("content-type", HeaderValue::from_static("application/json"));
        headers.insert(
            "3gpp-sbi-access-token",
            HeaderValue::from_static("s3cret-jws"),
        );
        let mut req = Request::new(Method::POST, "https://nrf/oauth2/token?cb=s3cret-cb&x=1");
        req.headers = headers.clone();
        req.body = Some(bytes::Bytes::from_static(
            b"client_assertion=s3cret-assertion",
        ));
        let shown = format!("{req:?}");
        let resp = Response {
            status: StatusCode::OK,
            headers: headers.clone(),
            body: bytes::Bytes::from_static(br#"{"access_token":"s3cret-access"}"#),
        };
        let incoming = Incoming {
            query: Some("token=s3cret-q&b=2".into()),
            headers,
            body: bytes::Bytes::from_static(b"s3cret-body"),
            ..Default::default()
        };
        let q = crate::serve::QueryParams::parse(Some("token=s3cret-p&a=1"));
        let all = format!("{shown} {resp:?} {incoming:?} {q:?}");
        assert!(!all.contains("s3cret"), "{all}");
        // what helps a person reading the log is still there
        assert!(
            shown.contains("POST")
                && shown.contains("https://nrf/oauth2/token?cb=<redacted>&x=<redacted>")
        );
        assert!(shown.contains("application/json") && shown.contains("<33 bytes>"));
        assert!(format!("{resp:?}").contains("200"));
        assert!(format!("{incoming:?}").contains("?token=<redacted>&b=<redacted>"));
    }

    #[test]
    fn prints_a_marker_and_keeps_option_shape() {
        assert_eq!(format!("{:?}", Redacted), "<redacted>");
        let some = Some("s3cret").map(|_| Redacted);
        assert_eq!(format!("{some:?}"), "Some(<redacted>)");
        assert_eq!(format!("{:?}", None::<&str>.map(|_| Redacted)), "None");
    }
}
