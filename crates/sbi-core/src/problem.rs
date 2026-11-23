//! Minimal `application/problem+json` body for errors raised by the runtime itself.
//!
//! The full TS 29.571 `ProblemDetails` type is generated from the spec (in `sbi-base`) and is what
//! operation response enums carry. This type is a wire-compatible *subset* used only for errors the
//! framework produces (malformed body, unsupported media type, unimplemented operation, …). It cannot
//! depend on the generated type, because the generated crates depend on this one. `cause` is left to
//! the caller: its values are defined in TS 29.500 prose, not in the OpenAPI files.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenericProblem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
}

impl GenericProblem {
    pub fn new(status: u16, title: impl Into<String>) -> Self {
        GenericProblem {
            status: Some(status),
            title: Some(title.into()),
            ..Self::default()
        }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn cause(mut self, cause: impl Into<String>) -> Self {
        self.cause = Some(cause.into());
        self
    }
    pub fn bad_request(detail: impl Into<String>) -> Self {
        Self::new(400, "Bad Request").detail(detail)
    }
    pub fn unsupported_media_type(detail: impl Into<String>) -> Self {
        Self::new(415, "Unsupported Media Type").detail(detail)
    }
    pub fn internal(detail: impl Into<String>) -> Self {
        Self::new(500, "Internal Server Error").detail(detail)
    }
    pub fn not_implemented(operation: &str) -> Self {
        Self::new(501, "Not Implemented")
            .detail(format!("operation `{operation}` is not implemented"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialises_only_set_fields() {
        let p = GenericProblem::bad_request("oops").cause("X");
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            r#"{"title":"Bad Request","status":400,"detail":"oops","cause":"X"}"#
        );
        assert_eq!(GenericProblem::not_implemented("Foo").status, Some(501));
    }
}
