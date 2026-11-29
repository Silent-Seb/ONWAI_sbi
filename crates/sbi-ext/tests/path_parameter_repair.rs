//! Eight operations have a path placeholder the spec does not declare as a parameter (or declares under
//! another name, TS 29.505 `{ueGroupId}` vs `externalGroupId`). Their client used to fail on every call
//! ("no value for path parameter") and their router answered `400` for every request.
//!
//! slice-roots: nadm_dm::@client, nadm_dm::@server, aiot_data::@client

use std::sync::Mutex;

use sbi_core::client::{Request, Response, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};
use sbi_ext::nadm_dm::client::NadmDmClient;

#[derive(Default)]
struct Spy(Mutex<Vec<String>>);

impl Transport for &Spy {
    async fn send(&self, request: Request) -> sbi_core::Result<Response> {
        self.0.lock().unwrap().push(request.url);
        Ok(Response {
            status: StatusCode::NO_CONTENT,
            headers: HeaderMap::new(),
            body: Default::default(),
        })
    }
}

#[tokio::test]
async fn the_client_builds_the_url_of_an_undeclared_placeholder() {
    let spy = Spy::default();
    let client = NadmDmClient::new(&spy, "http://nf.example");
    client
        .unsubscribe_to_af_authorization_data_change("sub-1")
        .await
        .expect("the URL can be built");
    let url = spy.0.lock().unwrap()[0].clone();
    assert!(
        url.ends_with("/af-authorization-data/subscriptions/sub-1"),
        "{url}"
    );
}

struct Idle;
impl sbi_ext::nadm_dm::server::NadmDmService for Idle {}

#[tokio::test]
async fn the_router_reads_the_placeholder_it_routes() {
    let app = sbi_ext::nadm_dm::server::router(std::sync::Arc::new(Idle));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let url = format!(
        "http://{addr}{}/af-authorization-data/subscriptions/sub-1",
        sbi_ext::nadm_dm::BASE_PATH
    );
    let r = sbi_core::client::ReqwestTransport::new()
        .unwrap()
        .send(Request::new(Method::DELETE, url))
        .await
        .unwrap();
    // routed to the (unimplemented) operation, not rejected for a missing path parameter
    assert_eq!(r.status, StatusCode::NOT_IMPLEMENTED);
}
