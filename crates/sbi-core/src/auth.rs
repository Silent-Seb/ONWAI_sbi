//! OAuth2 access-token provisioning (TS 33.501 / TS 29.510 client-credentials flow).
//!
//! The actual NRF `Nnrf_AccessToken` exchange needs the generated types, so it lives in a crate above
//! `sbi-core`; this module defines only the seam generated clients call.

use std::future::Future;

use crate::error::Result;

/// Supplies a bearer token for a service scope (e.g. `"namf-comm"`), or `None` when the deployment does
/// not use OAuth2 (the specs allow this: `security: [ {}, oAuth2ClientCredentials: [...] ]`).
pub trait TokenProvider: Send + Sync {
    fn token(&self, scope: &str) -> impl Future<Output = Result<Option<String>>> + Send;
}

/// No authorisation header is sent.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoAuth;

impl TokenProvider for NoAuth {
    async fn token(&self, _scope: &str) -> Result<Option<String>> {
        Ok(None)
    }
}

/// Always returns the same token (tests, pre-provisioned deployments).
#[derive(Clone)]
pub struct StaticToken(pub String);

// not derived: a bearer token must not end up in logs through `{:?}` of a client
impl std::fmt::Debug for StaticToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StaticToken(<redacted>)")
    }
}

impl TokenProvider for StaticToken {
    async fn token(&self, _scope: &str) -> Result<Option<String>> {
        Ok(Some(self.0.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_does_not_contain_the_token() {
        let text = format!("{:?}", StaticToken("s3cret".into()));
        assert!(!text.contains("s3cret"), "{text}");
    }
}
