//! `$ref` parsing, collection and JSON-pointer resolution.

use crate::loader::Value;

/// A parsed `$ref` target: an optional file plus a JSON pointer inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefTarget {
    /// `None` for a local reference (`#/components/...`).
    pub file: Option<String>,
    /// JSON pointer without the leading `#` (empty = whole document).
    pub pointer: String,
    /// The raw file part contained a directory component (`./X.yaml`, `../Y.yaml`).
    pub had_dir: bool,
}

impl RefTarget {
    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim();
        let (file_part, pointer) = raw.split_once('#').unwrap_or((raw, ""));
        let had_dir = file_part.contains('/');
        let file = (!file_part.is_empty()).then(|| {
            file_part
                .rsplit('/')
                .next()
                .unwrap_or(file_part)
                .to_string()
        });
        RefTarget {
            file,
            pointer: pointer.to_string(),
            had_dir,
        }
    }
}

/// Appends every `$ref` string found anywhere below `v` to `out`.
pub fn collect_refs(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Mapping(m) => {
            for (k, val) in m {
                if k.as_str() == Some("$ref")
                    && let Some(s) = val.as_str()
                {
                    out.push(s.to_string());
                    continue;
                }
                collect_refs(val, out);
            }
        }
        Value::Sequence(s) => s.iter().for_each(|x| collect_refs(x, out)),
        _ => {}
    }
}

/// Resolves an RFC 6901 JSON pointer (`/components/schemas/Foo`) against `root`.
pub fn resolve_pointer<'a>(root: &'a Value, pointer: &str) -> Option<&'a Value> {
    if pointer.is_empty() {
        return Some(root);
    }
    // A `$ref` fragment is a URI fragment: percent-decode first, then apply RFC 6901.
    let pointer = percent_decode(pointer);
    let mut cur = root;
    for seg in pointer.strip_prefix('/')?.split('/') {
        let seg = seg.replace("~1", "/").replace("~0", "~");
        cur = match cur {
            Value::Mapping(_) => cur.get(seg.as_str())?,
            Value::Sequence(s) => s.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

/// Decodes `%XX` escapes (invalid escapes are kept verbatim).
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_escapes() {
        assert_eq!(percent_decode("/paths/~1a~1%7bid%7d"), "/paths/~1a~1{id}");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%7B"), "{");
        assert_eq!(percent_decode("%zz"), "%zz");
    }

    #[test]
    fn resolves_percent_encoded_path_refs() {
        let doc: Value = serde_yaml_ng::from_str("paths: {'/s/{id}': {get: {}}}").unwrap();
        assert!(resolve_pointer(&doc, "/paths/~1s~1%7bid%7d").is_some());
    }

    #[test]
    fn parses_refs() {
        let r = RefTarget::parse("TS29571_CommonData.yaml#/components/schemas/Snssai");
        assert_eq!(r.file.as_deref(), Some("TS29571_CommonData.yaml"));
        assert_eq!(r.pointer, "/components/schemas/Snssai");
        assert!(!r.had_dir);

        let l = RefTarget::parse("#/components/schemas/X");
        assert_eq!(l.file, None);

        let d = RefTarget::parse("./A.yaml#/x");
        assert_eq!(d.file.as_deref(), Some("A.yaml"));
        assert!(d.had_dir);
    }

    #[test]
    fn resolves_pointers() {
        let doc: Value = serde_yaml_ng::from_str("a: {b/c: [10, 20], 'd~e': 1}").unwrap();
        assert_eq!(
            resolve_pointer(&doc, "/a/b~1c/1").and_then(Value::as_i64),
            Some(20)
        );
        assert_eq!(
            resolve_pointer(&doc, "/a/d~0e").and_then(Value::as_i64),
            Some(1)
        );
        assert!(resolve_pointer(&doc, "/a/zzz").is_none());
        assert!(resolve_pointer(&doc, "").is_some());
    }
}
