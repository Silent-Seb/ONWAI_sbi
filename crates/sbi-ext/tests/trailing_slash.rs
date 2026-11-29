//! Three spec paths end in `/` (`…/network-assistance-sessions/`) and four operations sit at the root
//! path `/` of a service. The URL a client sends and the URL a router accepts are the spec's, slash included.
//!
//! slice-roots: maf_session_handling_network_assistance::@client, mo_lcs_notify::@client, mo_lcs_notify::@server

use std::sync::Mutex;

use sbi_core::client::{Request, Response, Transport};
use sbi_core::http::{HeaderMap, StatusCode};
use sbi_ext::maf_session_handling_network_assistance::client::MafSessionHandlingNetworkAssistanceClient;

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
async fn a_client_keeps_the_trailing_slash_of_the_spec_path() {
    let spy = Spy::default();
    let client = MafSessionHandlingNetworkAssistanceClient::new(&spy, "http://nf.example");
    let _ = client.create_network_assistance_session("p1", None).await;
    let urls = spy.0.lock().unwrap();
    assert!(
        urls[0].ends_with("/provisioning-sessions/p1/network-assistance-sessions/"),
        "{}",
        urls[0]
    );
}

struct Idle;
impl sbi_ext::mo_lcs_notify::server::MoLcsNotifyService for Idle {}
impl sbi_ext::maf_session_handling_network_assistance::server::MafSessionHandlingNetworkAssistanceService
    for Idle
{
}

async fn serve(app: sbi_core::server::Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

async fn status_of(method: sbi_core::http::Method, url: String) -> StatusCode {
    let transport = sbi_core::client::ReqwestTransport::new().unwrap();
    transport
        .send(Request::new(method, url))
        .await
        .unwrap()
        .status
}

#[tokio::test]
async fn a_router_accepts_the_spec_path_with_its_trailing_slash() {
    let root = serve(
        sbi_ext::maf_session_handling_network_assistance::server::router(std::sync::Arc::new(Idle)),
    )
    .await;
    let url = format!(
        "{root}{}/provisioning-sessions/p1/network-assistance-sessions/",
        sbi_ext::maf_session_handling_network_assistance::BASE_PATH
    );
    assert_ne!(
        status_of(sbi_core::http::Method::POST, url).await,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_service_whose_only_path_is_the_root_answers_there() {
    let root = serve(sbi_ext::mo_lcs_notify::server::router(std::sync::Arc::new(
        Idle,
    )))
    .await;
    let base = sbi_ext::mo_lcs_notify::BASE_PATH;
    for url in [format!("{root}{base}/"), format!("{root}{base}")] {
        assert_ne!(
            status_of(sbi_core::http::Method::POST, url.clone()).await,
            StatusCode::NOT_FOUND,
            "{url}"
        );
    }
    // and the URL our own client builds (`expand_path("/")` then `SbiClient::url`) is the spec's
    let spy = Spy::default();
    let client = sbi_core::client::SbiClient::new(&spy, "http://nf.example");
    assert_eq!(
        client.url(base, "/"),
        "http://nf.example/3gpp-mo-lcs-notify/v1/"
    );
}

#[tokio::test]
async fn a_path_nobody_serves_and_a_wrong_method_are_problems_not_empty_answers() {
    let root = serve(sbi_ext::mo_lcs_notify::server::router(std::sync::Arc::new(
        Idle,
    )))
    .await;
    let transport = sbi_core::client::ReqwestTransport::new().unwrap();
    for (method, path, status) in [
        ("GET", "/3gpp-mo-lcs-notify/v1", 405),
        ("POST", "/3gpp-mo-lcs-notify/v1/zzz", 404),
        ("POST", "/nothing", 404),
    ] {
        let r = transport
            .send(Request::new(
                method.parse().unwrap(),
                format!("{root}{path}"),
            ))
            .await
            .unwrap();
        assert_eq!(r.status.as_u16(), status, "{method} {path}");
        assert_eq!(
            r.headers["content-type"], "application/problem+json",
            "{method} {path}"
        );
        let p: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        assert_eq!(p["status"], status);
    }
}
