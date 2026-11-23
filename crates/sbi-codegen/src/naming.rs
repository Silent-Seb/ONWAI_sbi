//! Mapping of OpenAPI names to Rust identifiers.
//!
//! 3GPP names are mostly `UpperCamelCase` schema names and `lowerCamelCase` properties, but also contain
//! hyphens (`AmfFunction-Single`), leading digits (`5GCNfConnEcmInfo`), screaming-snake enum values
//! (`NON_3GPP_ACCESS`) and Rust keywords (`type`, `self`).

use std::collections::HashSet;

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

pub fn is_keyword(s: &str) -> bool {
    KEYWORDS.contains(&s)
}

fn tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
}

fn upper_first(t: &str) -> String {
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
        None => String::new(),
    }
}

/// Upper-cases the first *alphabetic* character (`3gpp` → `3Gpp`).
fn upper_first_alpha(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut done = false;
    for ch in t.chars() {
        if !done && ch.is_ascii_alphabetic() {
            out.push(ch.to_ascii_uppercase());
            done = true;
        } else {
            out.push(ch);
        }
    }
    out
}

fn finish_type(mut s: String, fallback: &str) -> String {
    if s.is_empty() {
        s = fallback.to_string();
    }
    if s.starts_with(|c: char| c.is_ascii_digit()) {
        s.insert(0, '_');
    }
    if is_keyword(&s) {
        s.push('_');
    }
    s
}

/// Type name from a schema name. Names that are already alphanumeric keep their spelling (only the
/// first letter is capitalised) so that 3GPP names such as `NFProfile` stay recognisable.
pub fn pascal(name: &str) -> String {
    finish_type(tokens(name).map(upper_first).collect(), "Unnamed")
}

/// Enum variant name from an enum value (`NON_3GPP_ACCESS` → `Non3GppAccess`, `eMBB` → `EMBB`).
pub fn variant(value: &str) -> String {
    let s: String = tokens(value)
        .map(|t| {
            let all_upper = t
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
            if all_upper && t.chars().any(|c| c.is_ascii_alphabetic()) {
                upper_first_alpha(&t.to_ascii_lowercase())
            } else {
                upper_first(t)
            }
        })
        .collect();
    finish_type(s, "Value")
}

/// `snake_case` identifier from a property or file name; keywords get a trailing `_`.
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_ascii_alphanumeric() {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            continue;
        }
        if c.is_ascii_uppercase() {
            let prev = i.checked_sub(1).map(|j| chars[j]);
            let next = chars.get(i + 1).copied();
            let boundary = match prev {
                Some(p) if p.is_ascii_lowercase() || p.is_ascii_digit() => true,
                Some(p) if p.is_ascii_uppercase() => next.is_some_and(|n| n.is_ascii_lowercase()),
                _ => false,
            };
            if boundary && !out.ends_with('_') {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    let mut out = out.trim_end_matches('_').to_string();
    if out.is_empty() {
        out = "field".to_string();
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if is_keyword(&out) {
        out.push('_');
    }
    out
}

/// Module identifier for a spec file: `TS29518_Namf_Communication.yaml` → `namf_communication`.
/// Returns `(spec number, snake_case name)`; callers prefix the number when the name is not unique.
pub fn module_parts(file: &str) -> (String, String) {
    let stem = file.strip_suffix(".yaml").unwrap_or(file);
    match stem.split_once('_') {
        Some((head, rest))
            if head.starts_with("TS") && head[2..].chars().all(|c| c.is_ascii_digit()) =>
        {
            (head[2..].to_string(), snake(rest))
        }
        _ => (String::new(), snake(stem)),
    }
}

/// Hands out unique identifiers within one scope.
#[derive(Debug, Default, Clone)]
pub struct Registry(HashSet<String>);

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    /// Reserves `base`, or `base2`, `base3`, … if taken, and returns the reserved identifier.
    pub fn alloc(&mut self, base: &str) -> String {
        let mut candidate = base.to_string();
        let mut n = 2;
        while !self.0.insert(candidate.clone()) {
            candidate = format!("{base}{n}");
            n += 1;
        }
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_names() {
        assert_eq!(pascal("Snssai"), "Snssai");
        assert_eq!(pascal("NFProfile"), "NFProfile");
        assert_eq!(pascal("ueContext"), "UeContext");
        assert_eq!(pascal("AmfFunction-Single"), "AmfFunctionSingle");
        assert_eq!(pascal("5GCNfConnEcmInfo"), "_5GCNfConnEcmInfo");
        assert_eq!(pascal("dateTime-Type"), "DateTimeType");
        assert_eq!(pascal("Self"), "Self_");
        assert_eq!(pascal("---"), "Unnamed");
    }

    #[test]
    fn variant_names() {
        assert_eq!(variant("NON_3GPP_ACCESS"), "Non3GppAccess");
        assert_eq!(variant("3GPP_ACCESS"), "_3GppAccess");
        assert_eq!(variant("ACTIVE"), "Active");
        assert_eq!(variant("eMBB"), "EMBB");
        assert_eq!(variant("IPv4"), "IPv4");
        assert_eq!(variant("1"), "_1");
        assert_eq!(variant("application/json"), "ApplicationJson");
        assert_eq!(variant(""), "Value");
    }

    #[test]
    fn field_names() {
        assert_eq!(snake("supportedFeatures"), "supported_features");
        assert_eq!(snake("nfInstanceID"), "nf_instance_id");
        assert_eq!(snake("n1MessageContainer"), "n1_message_container");
        assert_eq!(snake("pduSessionId"), "pdu_session_id");
        assert_eq!(snake("type"), "type_");
        assert_eq!(snake("self"), "self_");
        assert_eq!(snake("5gGuti"), "_5g_guti");
        assert_eq!(snake("href"), "href");
        assert_eq!(snake("UE_IP"), "ue_ip");
        assert_eq!(snake("snssai-list"), "snssai_list");
        assert_eq!(snake("$"), "field");
    }

    #[test]
    fn module_names() {
        assert_eq!(
            module_parts("TS29518_Namf_Communication.yaml"),
            ("29518".into(), "namf_communication".into())
        );
        assert_eq!(
            module_parts("TS29555_N5g-ddnmf_Discovery.yaml").1,
            "n5g_ddnmf_discovery"
        );
        assert_eq!(
            module_parts("TS29549_SS_ADAE_LocationRelatedUeGroupAnalytics.yaml").1,
            "ss_adae_location_related_ue_group_analytics"
        );
        assert_eq!(
            module_parts("TS29222_CAPIF_Publish_Service_API.yaml").1,
            "capif_publish_service_api"
        );
    }

    #[test]
    fn registry_dedupes() {
        let mut r = Registry::new();
        assert_eq!(r.alloc("A"), "A");
        assert_eq!(r.alloc("A"), "A2");
        assert_eq!(r.alloc("A"), "A3");
    }
}
