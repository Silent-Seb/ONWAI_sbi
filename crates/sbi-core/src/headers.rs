//! Media types and the 3GPP custom HTTP headers.
//!
//! Header names come from `TS29500_CustomHeaders.abnf`, `TS29502_…`, `TS29504_…` and `TS29573_…` in the
//! spec repository. HTTP header names are case-insensitive; `http::HeaderName` stores them in lower case.

use http::HeaderName;

pub const APPLICATION_JSON: &str = "application/json";
pub const APPLICATION_PROBLEM_JSON: &str = "application/problem+json";
pub const APPLICATION_JSON_PATCH: &str = "application/json-patch+json";
pub const APPLICATION_MERGE_PATCH: &str = "application/merge-patch+json";
pub const APPLICATION_OCTET_STREAM: &str = "application/octet-stream";
pub const APPLICATION_FORM: &str = "application/x-www-form-urlencoded";
pub const MULTIPART_RELATED: &str = "multipart/related";

/// Returns the lower-cased media type without parameters (`"Application/JSON; charset=utf-8"` →
/// `"application/json"`).
pub fn media_essence(content_type: &str) -> String {
    content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// `true` for `application/json`, `application/problem+json` and other `+json` types.
pub fn is_json(content_type: &str) -> bool {
    let m = media_essence(content_type);
    m == APPLICATION_JSON || m.ends_with("+json")
}

/// What a media type means to generated code; mirrors `sbi-codegen`'s classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// `application/json` and other `+json` types
    Json,
    JsonPatch,
    MergePatch,
    /// `application/problem+json`
    Problem,
    /// `multipart/related`, `multipart/mixed`, `multipart/parallel`
    Multipart,
    /// `application/x-www-form-urlencoded`
    Form,
    /// anything else: raw bytes
    Binary,
}

/// Classifies a `Content-Type` header value.
pub fn media_kind(content_type: &str) -> MediaKind {
    let e = media_essence(content_type);
    if e.contains("json-patch") {
        MediaKind::JsonPatch
    } else if e.contains("merge-patch") {
        MediaKind::MergePatch
    } else if e == APPLICATION_PROBLEM_JSON {
        MediaKind::Problem
    } else if matches!(
        e.as_str(),
        MULTIPART_RELATED | "multipart/mixed" | "multipart/parallel"
    ) {
        MediaKind::Multipart
    } else if e == APPLICATION_FORM {
        MediaKind::Form
    } else if e == APPLICATION_JSON || e.ends_with("+json") {
        MediaKind::Json
    } else {
        MediaKind::Binary
    }
}

macro_rules! sbi_headers {
    ($($(#[$m:meta])* $ident:ident => $name:literal,)*) => {
        $($(#[$m])* pub const $ident: HeaderName = HeaderName::from_static($name);)*
        /// Every header defined above, as lower-case names.
        pub const ALL_SBI_HEADERS: &[&str] = &[$($name),*];
    };
}

sbi_headers! {
    SBI_ACCESS_SCOPE => "3gpp-sbi-access-scope",
    SBI_ACCESS_TOKEN => "3gpp-sbi-access-token",
    SBI_ALTERNATE_CHF_ID => "3gpp-sbi-alternate-chf-id",
    SBI_BINDING => "3gpp-sbi-binding",
    SBI_BINDING_INDICATION_NOTIFY_RESTRICTED => "3gpp-sbi-binding-indication-notify-restricted",
    SBI_CALLBACK => "3gpp-sbi-callback",
    SBI_CLIENT_CREDENTIALS => "3gpp-sbi-client-credentials",
    SBI_CONSUMER_INFO => "3gpp-sbi-consumer-info",
    SBI_CORRELATION_INFO => "3gpp-sbi-correlation-info",
    SBI_INTERPLMN_PURPOSE => "3gpp-sbi-interplmn-purpose",
    SBI_LCI => "3gpp-sbi-lci",
    SBI_MAX_FORWARD_HOPS => "3gpp-sbi-max-forward-hops",
    SBI_MAX_RSP_TIME => "3gpp-sbi-max-rsp-time",
    SBI_MESSAGE_PRIORITY => "3gpp-sbi-message-priority",
    SBI_NF_PEER_INFO => "3gpp-sbi-nf-peer-info",
    SBI_NOTIF_ACCEPTED_ENCODING => "3gpp-sbi-notif-accepted-encoding",
    SBI_NRF_URI => "3gpp-sbi-nrf-uri",
    SBI_NRF_URI_CALLBACK => "3gpp-sbi-nrf-uri-callback",
    SBI_OCI => "3gpp-sbi-oci",
    SBI_ORIGINATING_NETWORK_ID => "3gpp-sbi-originating-network-id",
    SBI_OTHER_ACCESS_SCOPES => "3gpp-sbi-other-access-scopes",
    SBI_PRODUCER_ID => "3gpp-sbi-producer-id",
    SBI_REQUEST_INFO => "3gpp-sbi-request-info",
    SBI_RESPONSE_INFO => "3gpp-sbi-response-info",
    SBI_RETRY_INFO => "3gpp-sbi-retry-info",
    SBI_ROUTING_BINDING => "3gpp-sbi-routing-binding",
    SBI_SCP_API_ROOT => "3gpp-sbi-scp-apiroot",
    SBI_SELECTION_INFO => "3gpp-sbi-selection-info",
    SBI_SENDER_TIMESTAMP => "3gpp-sbi-sender-timestamp",
    SBI_SOURCE_NF_CLIENT_CREDENTIALS => "3gpp-sbi-source-nf-client-credentials",
    SBI_TARGET_API_ROOT => "3gpp-sbi-target-apiroot",
    SBI_TARGET_NF_GROUP_ID => "3gpp-sbi-target-nf-group-id",
    SBI_TARGET_NF_ID => "3gpp-sbi-target-nf-id",
    /// TS29502_CustomHeaders.abnf
    SBI_ORIGINATION_TIMESTAMP => "3gpp-sbi-origination-timestamp",
    /// TS29504_CustomHeaders.abnf
    SBI_ETAGS => "3gpp-sbi-etags",
    /// TS29504_CustomHeaders.abnf
    SBI_NOTIFICATION_CORRELATION => "3gpp-sbi-notification-correlation",
    /// TS29573_CustomHeaders.abnf
    CONNECT_REQ_INFO => "3gpp-connect-req-info",
    /// TS29573_CustomHeaders.abnf
    CONNECT_RESP_INFO => "3gpp-connect-resp-info",
    /// TS29573_CustomHeaders.abnf
    SBI_N32_HANDSHAKE_ID => "3gpp-sbi-n32-handshake-id",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_media_kinds() {
        assert_eq!(media_kind("application/json"), MediaKind::Json);
        assert_eq!(media_kind("application/3gppHal+json"), MediaKind::Json);
        assert_eq!(
            media_kind("application/3gpp-json-patch+json"),
            MediaKind::JsonPatch
        );
        assert_eq!(
            media_kind("application/merge-patch+json"),
            MediaKind::MergePatch
        );
        assert_eq!(
            media_kind("application/problem+json; charset=utf-8"),
            MediaKind::Problem
        );
        assert_eq!(
            media_kind("Multipart/Related; boundary=x"),
            MediaKind::Multipart
        );
        assert_eq!(media_kind("application/x-pem-file"), MediaKind::Binary);
    }

    #[test]
    fn media_types() {
        assert_eq!(
            media_essence("Application/JSON; charset=utf-8"),
            "application/json"
        );
        assert!(is_json("application/problem+json"));
        assert!(is_json("application/json"));
        assert!(!is_json("multipart/related; boundary=x"));
    }

    #[test]
    fn header_names_are_lowercase_and_distinct() {
        assert_eq!(SBI_MESSAGE_PRIORITY.as_str(), "3gpp-sbi-message-priority");
        let mut v = ALL_SBI_HEADERS.to_vec();
        let n = v.len();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), n);
        assert_eq!(n, 39);
    }
}
