//! `Content-Encoding` of HTTP bodies. TS 29.500 clause 6.9 and TS 29.510 clause 6.1.2.2.3 have producers
//! support `gzip` (IETF RFC 1952) in requests and responses, so that large payloads such as an NF profile
//! registration can be compressed; the declared `Content-Encoding` / `Accept-Encoding` header parameters of
//! the operations are for that.

use std::io::Read;

use bytes::Bytes;

/// Why a body could not be turned into the bytes the codec reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// A coding other than `identity` and `gzip` (the value is the header as received).
    Unsupported(String),
    /// The decompressed body is over the limit (a small compressed body can expand to gigabytes).
    TooLarge,
    /// The compressed data is damaged.
    Corrupt(String),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(c) => write!(f, "unsupported Content-Encoding `{c}`"),
            Self::TooLarge => f.write_str("the decompressed body is over the limit"),
            Self::Corrupt(e) => write!(f, "damaged gzip data: {e}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Undoes the `Content-Encoding` of `body`: `identity` (or none) leaves it, `gzip` / `x-gzip` is decompressed to at
/// most `limit` bytes, a list is undone last-to-first, anything else is [`DecodeError::Unsupported`].
pub fn decode_body(
    content_encoding: Option<&str>,
    body: Bytes,
    limit: usize,
) -> Result<Bytes, DecodeError> {
    let Some(header) = content_encoding else {
        return Ok(body);
    };
    let codings: Vec<String> = header
        .split(',')
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty() && c != "identity")
        .collect();
    let mut body = body;
    for coding in codings.iter().rev() {
        if coding != "gzip" && coding != "x-gzip" {
            return Err(DecodeError::Unsupported(header.to_string()));
        }
        if body.is_empty() {
            continue;
        }
        let mut out = Vec::new();
        let mut reader = flate2::read::MultiGzDecoder::new(&body[..]).take(limit as u64 + 1);
        reader
            .read_to_end(&mut out)
            .map_err(|e| DecodeError::Corrupt(e.to_string()))?;
        if out.len() > limit {
            return Err(DecodeError::TooLarge);
        }
        body = Bytes::from(out);
    }
    Ok(body)
}

/// Applies the `Content-Encoding` of a request to its (plain) body: `identity` (or none) leaves it, `gzip` is
/// compressed, a list is applied first-to-last (the order the header names them). Anything else is
/// [`DecodeError::Unsupported`].
pub fn encode_body(content_encoding: Option<&str>, body: Bytes) -> Result<Bytes, DecodeError> {
    let Some(header) = content_encoding else {
        return Ok(body);
    };
    let mut body = body;
    for coding in header
        .split(',')
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| !c.is_empty() && c != "identity")
    {
        if coding != "gzip" && coding != "x-gzip" {
            return Err(DecodeError::Unsupported(header.to_string()));
        }
        if body.is_empty() {
            continue;
        }
        use std::io::Write;
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&body)
            .and_then(|()| gz.try_finish())
            .map_err(|e| DecodeError::Corrupt(e.to_string()))?;
        body = Bytes::from(
            gz.finish()
                .map_err(|e| DecodeError::Corrupt(e.to_string()))?,
        );
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn gzip(data: &[u8]) -> Bytes {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        e.write_all(data).unwrap();
        Bytes::from(e.finish().unwrap())
    }

    #[test]
    fn identity_and_no_header_leave_the_body() {
        let b = Bytes::from_static(b"{}");
        assert_eq!(decode_body(None, b.clone(), 10).unwrap(), b);
        assert_eq!(decode_body(Some("identity"), b.clone(), 10).unwrap(), b);
    }

    #[test]
    fn gzip_is_decompressed_in_any_case_and_list_form() {
        let plain = br#"{"nfType":"AMF"}"#;
        for h in ["gzip", "GZIP", "x-gzip", "identity, gzip"] {
            assert_eq!(&decode_body(Some(h), gzip(plain), 1000).unwrap()[..], plain);
        }
    }

    #[test]
    fn other_codings_are_refused_and_damaged_data_is_named() {
        assert!(matches!(
            decode_body(Some("br"), Bytes::from_static(b"x"), 10),
            Err(DecodeError::Unsupported(_))
        ));
        assert!(matches!(
            decode_body(Some("gzip"), Bytes::from_static(b"not gzip"), 10),
            Err(DecodeError::Corrupt(_))
        ));
    }

    #[test]
    fn a_small_body_that_expands_past_the_limit_is_stopped() {
        let bomb = gzip(&vec![b'a'; 1 << 20]);
        assert!(bomb.len() < 4096);
        assert_eq!(
            decode_body(Some("gzip"), bomb.clone(), 1 << 10),
            Err(DecodeError::TooLarge)
        );
        assert_eq!(
            decode_body(Some("gzip"), bomb, 1 << 20).unwrap().len(),
            1 << 20
        );
    }

    #[test]
    fn a_request_body_is_compressed_as_the_header_says_and_reads_back() {
        let plain = Bytes::from_static(br#"{"nfType":"AMF","services":[1,2,3]}"#);
        assert_eq!(encode_body(None, plain.clone()).unwrap(), plain);
        assert_eq!(encode_body(Some("identity"), plain.clone()).unwrap(), plain);
        for h in ["gzip", "GZIP", "identity, gzip"] {
            let packed = encode_body(Some(h), plain.clone()).unwrap();
            assert_ne!(packed, plain, "{h}");
            assert_eq!(decode_body(Some(h), packed, 1000).unwrap(), plain, "{h}");
        }
        assert!(matches!(
            encode_body(Some("br"), plain),
            Err(DecodeError::Unsupported(_))
        ));
        assert!(encode_body(Some("gzip"), Bytes::new()).unwrap().is_empty());
    }

    #[test]
    fn an_empty_body_stays_empty() {
        assert!(
            decode_body(Some("gzip"), Bytes::new(), 10)
                .unwrap()
                .is_empty()
        );
    }
}
