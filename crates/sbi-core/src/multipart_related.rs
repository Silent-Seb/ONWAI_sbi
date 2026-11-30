//! `multipart/related` (RFC 2387) as used by SBI operations that carry binary N1/N2/SMS payloads next
//! to a JSON document (e.g. `Namf_Communication`, `Nsmf_PDUSession`, `Nsmsf_SMService`).
//!
//! The same message model carries `multipart/mixed` and `multipart/parallel` (`Nudsf_DataRepository`
//! records: a `meta` part followed by block parts); [`MultipartRelated::encode_as`] picks the subtype.
//!
//! By 3GPP convention the first part is the root JSON object (`jsonData`) and further parts are binary
//! payloads referenced from it by `Content-Id`. Parts are kept as raw bytes; the generated code decodes
//! the root with serde and hands out the binary parts untouched.

use std::sync::atomic::{AtomicU64, Ordering};

use bytes::Bytes;

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// `Content-Id` as written on the wire (3GPP uses plain tokens such as `n2Info`; RFC 2392 angle
    /// brackets are accepted on input and ignored when matching).
    pub content_id: Option<String>,
    pub content_type: String,
    pub body: Bytes,
}

impl Part {
    pub fn new(content_type: impl Into<String>, body: impl Into<Bytes>) -> Self {
        Part {
            content_id: None,
            content_type: content_type.into(),
            body: body.into(),
        }
    }
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.content_id = Some(id.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultipartRelated {
    /// `parts[0]` is the root part.
    pub parts: Vec<Part>,
}

fn bad(msg: impl Into<String>) -> Error {
    Error::Multipart(msg.into())
}

fn strip_brackets(id: &str) -> &str {
    id.trim().trim_start_matches('<').trim_end_matches('>')
}

/// A boundary unlikely to occur in payloads (time + process-wide counter; not a security token).
pub fn new_boundary() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "sbi-{nanos:x}-{:x}",
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

impl MultipartRelated {
    pub fn new(root: Part) -> Self {
        MultipartRelated { parts: vec![root] }
    }
    pub fn push(&mut self, part: Part) -> &mut Self {
        self.parts.push(part);
        self
    }
    pub fn root(&self) -> Option<&Part> {
        self.parts.first()
    }
    /// Finds a part by `Content-Id` (angle brackets ignored on both sides).
    pub fn part(&self, content_id: &str) -> Option<&Part> {
        let want = strip_brackets(content_id);
        self.parts.iter().find(|p| {
            p.content_id
                .as_deref()
                .is_some_and(|id| strip_brackets(id) == want)
        })
    }

    /// Serialises the message as `multipart/related`. Returns the `Content-Type` header value and the body.
    pub fn encode(&self, boundary: &str) -> Result<(String, Bytes)> {
        self.encode_as("related", boundary)
    }

    /// Serialises the message as `multipart/<subtype>` (`related`, `mixed` or `parallel`). Only `related`
    /// names its root part (`type`, `start`) in the `Content-Type`.
    pub fn encode_as(&self, subtype: &str, boundary: &str) -> Result<(String, Bytes)> {
        if !matches!(subtype, "related" | "mixed" | "parallel") {
            return Err(bad(format!("unsupported multipart subtype `{subtype}`")));
        }
        let root = self
            .root()
            .ok_or_else(|| bad(format!("a multipart/{subtype} message needs a first part")))?;
        if boundary.is_empty() || boundary.len() > 70 || boundary.contains(['"', '\r', '\n']) {
            return Err(bad("invalid boundary"));
        }
        let delim = format!("--{boundary}");
        let mut out: Vec<u8> = Vec::new();
        for p in &self.parts {
            // header values are written verbatim: a line break would inject headers or a part
            let id = p.content_id.as_deref().unwrap_or_default();
            if p.content_type.contains(['\r', '\n']) || id.contains(['\r', '\n']) {
                return Err(bad("part header values must not contain line breaks"));
            }
            if contains(&p.body, delim.as_bytes()) {
                return Err(bad(
                    "boundary occurs inside a part body; choose another boundary",
                ));
            }
            out.extend_from_slice(delim.as_bytes());
            out.extend_from_slice(b"\r\n");
            if let Some(id) = &p.content_id {
                out.extend_from_slice(format!("Content-Id: {id}\r\n").as_bytes());
            }
            out.extend_from_slice(format!("Content-Type: {}\r\n\r\n", p.content_type).as_bytes());
            out.extend_from_slice(&p.body);
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(format!("{delim}--\r\n").as_bytes());

        let mut ct = format!("multipart/{subtype}; boundary=\"{boundary}\"");
        if subtype == "related" {
            ct.push_str(&format!("; type=\"{}\"", root.content_type));
            if let Some(id) = &root.content_id {
                ct.push_str(&format!("; start=\"{id}\""));
            }
        }
        Ok((ct, Bytes::from(out)))
    }

    /// Parses a message given its `Content-Type` header value and body.
    pub fn decode(content_type: &str, body: &[u8]) -> Result<Self> {
        let boundary = boundary_param(content_type)?;
        let delim = format!("--{boundary}").into_bytes();

        // Positions of delimiter lines: at the very start, or right after a CRLF.
        let mut starts = Vec::new();
        let mut i = 0;
        while let Some(off) = find(&body[i..], &delim) {
            let pos = i + off;
            if pos == 0 || body[..pos].ends_with(b"\r\n") {
                starts.push(pos);
            }
            i = pos + delim.len();
        }
        if starts.is_empty() {
            return Err(bad("no boundary delimiter found"));
        }

        let mut parts = Vec::new();
        let mut closed = false;
        for (n, &pos) in starts.iter().enumerate() {
            let after = pos + delim.len();
            if body[after..].starts_with(b"--") {
                closed = true;
                break;
            }
            // skip optional transport padding then the CRLF ending the delimiter line
            let line_end = find(&body[after..], b"\r\n")
                .ok_or_else(|| bad("delimiter line is not terminated by CRLF"))?;
            if !body[after..after + line_end]
                .iter()
                .all(|b| *b == b' ' || *b == b'\t')
            {
                return Err(bad("unexpected characters after boundary delimiter"));
            }
            let content_start = after + line_end + 2;
            let next = *starts
                .get(n + 1)
                .ok_or_else(|| bad("missing closing delimiter"))?;
            // the CRLF preceding the next delimiter belongs to the delimiter
            let content_end = next.checked_sub(2).filter(|e| *e >= content_start);
            let content = content_end
                .map(|e| &body[content_start..e])
                .ok_or_else(|| bad("empty part"))?;
            parts.push(parse_part(content)?);
        }
        if !closed {
            return Err(bad("missing closing delimiter"));
        }
        if parts.is_empty() {
            return Err(bad("message has no parts"));
        }
        Ok(MultipartRelated { parts })
    }
}

fn parse_part(content: &[u8]) -> Result<Part> {
    let (head, body) = if content.starts_with(b"\r\n") {
        (&content[..0], &content[2..])
    } else {
        let sep =
            find(content, b"\r\n\r\n").ok_or_else(|| bad("part headers are not terminated"))?;
        (&content[..sep], &content[sep + 4..])
    };
    let head = std::str::from_utf8(head).map_err(|_| bad("part headers are not valid UTF-8"))?;
    let mut content_id = None;
    let mut content_type = None;
    for line in head.split("\r\n").filter(|l| !l.is_empty()) {
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| bad(format!("malformed part header `{line}`")))?;
        match name.trim().to_ascii_lowercase().as_str() {
            "content-id" => content_id = Some(strip_brackets(value).to_string()),
            "content-type" => content_type = Some(value.trim().to_string()),
            _ => {}
        }
    }
    Ok(Part {
        content_id,
        // RFC 2046: a part without Content-Type defaults to text/plain
        content_type: content_type.unwrap_or_else(|| "text/plain".to_string()),
        body: Bytes::copy_from_slice(body),
    })
}

fn boundary_param(content_type: &str) -> Result<String> {
    let mut it = content_type.split(';');
    let essence = it.next().unwrap_or("").trim().to_ascii_lowercase();
    if !matches!(
        essence.as_str(),
        "multipart/related" | "multipart/mixed" | "multipart/parallel"
    ) {
        return Err(bad(format!(
            "content type is `{essence}`, not multipart/related, mixed or parallel"
        )));
    }
    for p in it {
        if let Some((k, v)) = p.split_once('=')
            && k.trim().eq_ignore_ascii_case("boundary")
        {
            return Ok(v.trim().trim_matches('"').to_string());
        }
    }
    Err(bad("missing boundary parameter"))
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    find(hay, needle).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> MultipartRelated {
        let mut m = MultipartRelated::new(
            Part::new(
                "application/json",
                Bytes::from_static(br#"{"n2Info":{"contentId":"n2"}}"#),
            )
            .with_id("jsonData"),
        );
        // binary payload with CRLFs, dashes and a near-boundary sequence
        m.push(
            Part::new(
                "application/vnd.3gpp.ngap",
                Bytes::from_static(b"\x00\x01\r\n--almost\r\n\xff--\r\n"),
            )
            .with_id("n2"),
        );
        m
    }

    #[test]
    fn round_trips_binary_parts() {
        let m = sample();
        let (ct, body) = m.encode("B0UNDARY").unwrap();
        assert_eq!(
            ct,
            "multipart/related; boundary=\"B0UNDARY\"; type=\"application/json\"; start=\"jsonData\""
        );
        let back = MultipartRelated::decode(&ct, &body).unwrap();
        assert_eq!(back, m);
        assert_eq!(back.part("<n2>").unwrap().body.len(), 19);
        assert_eq!(back.root().unwrap().content_id.as_deref(), Some("jsonData"));
    }

    #[test]
    fn mixed_and_parallel_messages_have_a_boundary_and_no_related_parameters() {
        let m = sample();
        for sub in ["mixed", "parallel"] {
            let (ct, body) = m.encode_as(sub, "B0UNDARY").unwrap();
            assert_eq!(ct, format!("multipart/{sub}; boundary=\"B0UNDARY\""));
            assert_eq!(MultipartRelated::decode(&ct, &body).unwrap(), m);
        }
        assert!(m.encode_as("alternative", "b").is_err());
        assert!(
            MultipartRelated::decode("multipart/alternative; boundary=b", b"--b--\r\n").is_err()
        );
    }

    #[test]
    fn decodes_foreign_formatting() {
        let raw = b"preamble\r\n--b\r\nContent-Type: application/json\r\nContent-ID: <a>\r\n\r\n{}\r\n--b\r\n\r\nraw\r\n--b--\r\ntrailing";
        let m = MultipartRelated::decode("Multipart/Related; boundary=b", raw).unwrap();
        assert_eq!(m.parts.len(), 2);
        assert_eq!(m.parts[0].content_id.as_deref(), Some("a"));
        assert_eq!(&m.parts[1].body[..], b"raw");
        assert_eq!(m.parts[1].content_type, "text/plain");
    }

    #[test]
    fn rejects_malformed_messages() {
        assert!(MultipartRelated::decode("application/json", b"x").is_err());
        assert!(MultipartRelated::decode("multipart/related", b"x").is_err());
        assert!(
            MultipartRelated::decode("multipart/related; boundary=b", b"nothing here").is_err()
        );
        assert!(
            MultipartRelated::decode(
                "multipart/related; boundary=b",
                b"--b\r\nContent-Type: a/b\r\n\r\nx"
            )
            .is_err()
        );
        assert!(MultipartRelated::default().encode("b").is_err());
        let m = sample();
        assert!(
            m.encode("almost").is_err(),
            "boundary appearing in a body must be rejected"
        );
        assert!(m.encode("").is_err());
    }

    #[test]
    fn boundaries_differ() {
        assert_ne!(new_boundary(), new_boundary());
    }

    #[test]
    fn line_breaks_in_part_headers_are_rejected() {
        for (id, ct) in [
            (Some("a\r\nX-Evil: 1"), "application/json"),
            (None, "text/plain\r\n\r\nbody"),
        ] {
            let m = MultipartRelated {
                parts: vec![Part {
                    content_id: id.map(str::to_string),
                    content_type: ct.to_string(),
                    body: Bytes::from_static(b"{}"),
                }],
            };
            assert!(m.encode("B0UNDARY").is_err());
        }
    }
}
