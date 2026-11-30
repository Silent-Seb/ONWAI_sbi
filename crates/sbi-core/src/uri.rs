//! URL construction: `apiRoot` + base path + path template, path-segment and query encoding.

use std::fmt::Display;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;

use crate::error::{Error, Result};

/// RFC 3986 unreserved characters stay as they are; everything else is percent-encoded.
const ENCODE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Percent-encodes one path segment or query component.
pub fn encode_component(s: &str) -> String {
    utf8_percent_encode(s, ENCODE).to_string()
}

/// Like [`ENCODE`], but a `,` stays: it is the delimiter of an array in a path (`/a,b`, OpenAPI
/// `style: simple`), and RFC 3986 allows it in a segment.
const ENCODE_PATH: &AsciiSet = &ENCODE.remove(b',');

/// Renders a parameter value the way OpenAPI puts it into a URL or header: strings and numbers/bools as
/// plain text, anything else (objects, arrays) as compact JSON.
pub fn value_to_string<T: Serialize + ?Sized>(value: &T) -> Result<String> {
    Ok(match serde_json::to_value(value).map_err(Error::Encode)? {
        serde_json::Value::String(s) => s,
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        other => other.to_string(),
    })
}

/// Renders an array parameter in the default path style (`simple`): the items, comma separated
/// (`AM,SMF_SEL`).
pub fn list_to_string<T: Serialize>(values: &[T]) -> Result<String> {
    Ok(values
        .iter()
        .map(value_to_string)
        .collect::<Result<Vec<_>>>()?
        .join(","))
}

/// Joins `apiRoot` (e.g. `https://amf.example.com:8080`), the service base path (`/namf-comm/v1`) and a
/// path (`/ue-contexts/imsi-001010000000001`), normalising the slashes between them.
///
/// A trailing `/` of `path` is kept: a server tells `/sessions/` from `/sessions`, and the spec's
/// path is the one to send (three TS 26 paths end in `/`, and `/` after a base path is the service root).
pub fn join_url(api_root: &str, base_path: &str, path: &str) -> String {
    let mut url = api_root.trim_end_matches('/').to_string();
    for part in [base_path, path] {
        let part = part.trim_matches('/');
        if !part.is_empty() {
            url.push('/');
            url.push_str(part);
        }
    }
    if path.ends_with('/') {
        url.push('/');
    }
    url
}

/// URL of a callback whose spec expression fixes a path after the URI taken from the request
/// (`{$request.body#/notificationUri}/update`): `base` without a trailing `/`, then `suffix`.
///
/// A callback URI may carry a query (`http://amf/notif?id=7`): the path is extended and the query stays a query,
/// so the suffix never ends up inside it. A fragment is not sent in HTTP and is dropped.
pub fn callback_url(base: &str, suffix: &str) -> String {
    let base = base.split('#').next().unwrap_or(base);
    let (path, query) = match base.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (base, None),
    };
    let mut url = format!("{}{suffix}", path.trim_end_matches('/'));
    if let Some(q) = query {
        url.push('?');
        url.push_str(q);
    }
    url
}

/// Expands a path template (`/ue-contexts/{ueContextId}`) with encoded values.
///
/// Returns an error if a placeholder has no value or a value is unused.
pub fn expand_path(template: &str, params: &[(&str, &str)]) -> Result<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut used = 0;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find('}')
            .ok_or_else(|| Error::Url(format!("unclosed `{{` in path template `{template}`")))?
            + start;
        let name = &rest[start + 1..end];
        let (_, value) = params
            .iter()
            .find(|(n, _)| *n == name)
            .ok_or_else(|| Error::Url(format!("no value for path parameter `{name}`")))?;
        out.push_str(&utf8_percent_encode(value, ENCODE_PATH).to_string());
        used += 1;
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    if used != params.len() {
        return Err(Error::Url(format!(
            "unused path parameter(s) for template `{template}`"
        )));
    }
    Ok(out)
}

/// Query-string builder following OpenAPI `style: form`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query(Vec<Pair>);

/// A query pair; `encoded` values (arrays with `explode: false`) already carry their delimiters.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pair {
    name: String,
    value: String,
    encoded: bool,
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push(&mut self, name: &str, value: impl Display) -> &mut Self {
        self.0.push(Pair {
            name: name.to_string(),
            value: value.to_string(),
            encoded: false,
        });
        self
    }
    /// `name=a,b`: each element is encoded, the commas between them are the array delimiter and are not.
    fn push_joined(&mut self, name: &str, parts: &[String]) {
        let value = parts
            .iter()
            .map(|p| encode_component(p))
            .collect::<Vec<_>>()
            .join(",");
        self.0.push(Pair {
            name: name.to_string(),
            value,
            encoded: true,
        });
    }
    pub fn push_opt(&mut self, name: &str, value: Option<impl Display>) -> &mut Self {
        if let Some(v) = value {
            self.push(name, v);
        }
        self
    }
    /// `explode: true` (the OpenAPI default for `form`): `?a=1&a=2`.
    pub fn push_exploded<T: Display>(&mut self, name: &str, values: &[T]) -> &mut Self {
        for v in values {
            self.push(name, v);
        }
        self
    }
    /// `explode: false`: `?a=1,2`. Nothing is added for an empty slice.
    pub fn push_csv<T: Display>(&mut self, name: &str, values: &[T]) -> &mut Self {
        if !values.is_empty() {
            let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
            self.push_joined(name, &parts);
        }
        self
    }
    /// Any serialisable value, rendered with [`value_to_string`] (enums, newtypes, `ExtEnum`, …).
    pub fn push_value<T: Serialize + ?Sized>(
        &mut self,
        name: &str,
        value: &T,
    ) -> Result<&mut Self> {
        let text = value_to_string(value)?;
        Ok(self.push(name, text))
    }
    /// `explode: true`: one `name=value` pair per element.
    pub fn push_values_exploded<T: Serialize>(
        &mut self,
        name: &str,
        values: &[T],
    ) -> Result<&mut Self> {
        for v in values {
            self.push_value(name, v)?;
        }
        Ok(self)
    }
    /// `explode: false`: `name=a,b,c`. Nothing is added for an empty slice.
    pub fn push_values_csv<T: Serialize>(&mut self, name: &str, values: &[T]) -> Result<&mut Self> {
        if values.is_empty() {
            return Ok(self);
        }
        let parts = values
            .iter()
            .map(value_to_string)
            .collect::<Result<Vec<_>>>()?;
        self.push_joined(name, &parts);
        Ok(self)
    }
    /// Parameters declared with `content: application/json` carry JSON text in the query value.
    pub fn push_json<T: Serialize + ?Sized>(&mut self, name: &str, value: &T) -> Result<&mut Self> {
        let text = serde_json::to_string(value).map_err(Error::Encode)?;
        Ok(self.push(name, text))
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// `a=1&b=x%20y` (no leading `?`).
    pub fn encode(&self) -> String {
        self.0
            .iter()
            .map(|p| {
                let value = if p.encoded {
                    p.value.clone()
                } else {
                    encode_component(&p.value)
                };
                format!("{}={}", encode_component(&p.name), value)
            })
            .collect::<Vec<_>>()
            .join("&")
    }
    /// Appends the encoded query to `url` (if non-empty).
    pub fn append_to(&self, url: &mut String) {
        if !self.is_empty() {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&self.encode());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_urls() {
        assert_eq!(
            join_url("https://h:80/", "/namf-comm/v1", "/ue-contexts/x"),
            "https://h:80/namf-comm/v1/ue-contexts/x"
        );
        assert_eq!(join_url("https://h", "", "/"), "https://h/");
        // a trailing slash of the path is part of the resource name
        assert_eq!(
            join_url("https://h", "/svc/v1", "/sessions/"),
            "https://h/svc/v1/sessions/"
        );
        assert_eq!(join_url("https://h", "/svc/v1", "/"), "https://h/svc/v1/");
        assert_eq!(
            join_url("https://h", "/svc/v1/", "/sessions"),
            "https://h/svc/v1/sessions"
        );
    }

    #[test]
    fn expands_and_encodes_path_params() {
        assert_eq!(
            expand_path(
                "/ue-contexts/{id}/n1/{x}",
                &[("id", "imsi-001/01"), ("x", "a b")]
            )
            .unwrap(),
            "/ue-contexts/imsi-001%2F01/n1/a%20b"
        );
        assert!(expand_path("/a/{id}", &[]).is_err());
        assert!(expand_path("/a", &[("id", "1")]).is_err());
        assert!(expand_path("/a/{id", &[("id", "1")]).is_err());
    }

    #[test]
    fn stringifies_values_like_openapi() {
        assert_eq!(value_to_string("a b").unwrap(), "a b");
        assert_eq!(value_to_string(&42).unwrap(), "42");
        assert_eq!(value_to_string(&true).unwrap(), "true");
        assert_eq!(
            value_to_string(&serde_json::json!({"a": 1})).unwrap(),
            r#"{"a":1}"#
        );
        let mut q = Query::new();
        q.push_value("t", "AMF").unwrap();
        q.push_values_exploded("s", &[1, 2]).unwrap();
        q.push_values_csv("c", &["x", "y"]).unwrap();
        q.push_values_csv("none", &[] as &[u8]).unwrap();
        assert_eq!(q.encode(), "t=AMF&s=1&s=2&c=x,y");
        assert_eq!(list_to_string(&["AM", "SMF_SEL"]).unwrap(), "AM,SMF_SEL");
        // the delimiter of an array stays a comma on the wire; a comma inside an element does not
        let mut q = Query::new();
        q.push_values_csv("c", &["a b", "x,y"]).unwrap();
        assert_eq!(q.encode(), "c=a%20b,x%2Cy");
        assert_eq!(
            expand_path("/s/{ids}", &[("ids", "a,b")]).unwrap(),
            "/s/a,b"
        );
        assert_eq!(
            expand_path("/s/{id}", &[("id", "a/b c")]).unwrap(),
            "/s/a%2Fb%20c"
        );
        assert_eq!(list_to_string(&[] as &[u8]).unwrap(), "");
    }

    #[test]
    fn callback_url_appends_the_fixed_path_once() {
        assert_eq!(
            callback_url("http://amf/notif", "/update"),
            "http://amf/notif/update"
        );
        assert_eq!(
            callback_url("http://amf/notif/", "/update"),
            "http://amf/notif/update"
        );
        // a query stays a query; a fragment is dropped
        assert_eq!(
            callback_url("http://amf/notif?id=7&x=a/b", "/update"),
            "http://amf/notif/update?id=7&x=a/b"
        );
        assert_eq!(
            callback_url("http://amf/notif/?id=7#frag", "/update"),
            "http://amf/notif/update?id=7"
        );
    }

    #[test]
    fn builds_queries() {
        let mut q = Query::new();
        q.push("target-nf-type", "AMF")
            .push_opt("limit", Some(5))
            .push_opt("none", None::<u8>)
            .push_exploded("snssais", &["1", "2"])
            .push_csv("tai", &["a", "b"])
            .push_csv("empty", &[] as &[u8]);
        q.push_json("filter", &serde_json::json!({"a": 1})).unwrap();
        // slices (required array parameters) are unsized
        q.push_json("specs", &[1, 2][..]).unwrap();
        assert_eq!(
            q.encode(),
            "target-nf-type=AMF&limit=5&snssais=1&snssais=2&tai=a,b&filter=%7B%22a%22%3A1%7D&specs=%5B1%2C2%5D"
        );
        let mut url = "https://h/x".to_string();
        q.append_to(&mut url);
        assert!(url.starts_with("https://h/x?target-nf-type=AMF"));
    }
}
