//! TS 26.512 services list only per-operation OAuth2 scopes (`content-hosting-configuration_create`, …),
//! no service-wide one. A generated client must ask its `TokenProvider` for the scope of the operation it
//! is about to call, not for the first operation's scope for everything.
//!
//! slice-roots: mas_configuration_content_hosting::@client

use std::sync::Mutex;

use sbi_core::auth::TokenProvider;
use sbi_core::client::{Request, Response, Transport};
use sbi_core::http::{HeaderMap, StatusCode};
use sbi_ext::mas_configuration_content_hosting::client::MasConfigurationContentHostingClient;

/// Answers 204 to everything.
struct Silent;

impl Transport for Silent {
    async fn send(&self, _request: Request) -> sbi_core::Result<Response> {
        Ok(Response {
            status: StatusCode::NO_CONTENT,
            headers: HeaderMap::new(),
            body: Default::default(),
        })
    }
}

#[derive(Default)]
struct Recorder(Mutex<Vec<String>>);

impl TokenProvider for &Recorder {
    async fn token(&self, scope: &str) -> sbi_core::Result<Option<String>> {
        self.0.lock().unwrap().push(scope.to_string());
        Ok(None)
    }
}

#[tokio::test]
async fn each_operation_requests_its_own_scope() {
    let scopes = Recorder::default();
    let client =
        MasConfigurationContentHostingClient::new(Silent, "http://nf.example").with_auth(&scopes);
    let _ = client.destroy_content_hosting_configuration("a").await;
    let _ = client.enumerate_content_hosting_configurations().await;
    assert_eq!(
        *scopes.0.lock().unwrap(),
        [
            "content-hosting-configuration_destroy",
            "content-hosting-configuration_enumerate"
        ]
    );
}
