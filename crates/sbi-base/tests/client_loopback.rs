//! The generated `Nnrf_NFManagement` client against a mock NRF over a real loopback socket.
//!
//! slice-roots: nnrf_nf_management::@client

use axum::Router;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sbi_base::nnrf_nf_management::client::NnrfNfManagementClient;
use sbi_base::nnrf_nf_management::ops::{
    GetNfInstanceOptions, GetNfInstanceResponse, RegisterNfInstanceOptions,
    RegisterNfInstanceResponse,
};
use sbi_base::nnrf_nf_management::types::NFProfile;
use sbi_core::auth::StaticToken;
use sbi_core::client::ReqwestTransport;
use serde_json::{Value, json};

fn profile_json(id: &str) -> Value {
    json!({"nfInstanceId": id, "nfType": "AMF", "nfStatus": "REGISTERED", "fqdn": "amf.example.com"})
}

fn problem(status: StatusCode, cause: &str) -> Response {
    let body = json!({"title": "problem", "status": status.as_u16(), "cause": cause});
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        body.to_string(),
    )
        .into_response()
}

fn authorised(h: &HeaderMap) -> bool {
    h.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) == Some("Bearer token-1")
}

async fn put_profile(Path(id): Path<String>, h: HeaderMap, body: String) -> Response {
    if !authorised(&h) {
        return problem(StatusCode::UNAUTHORIZED, "NO_TOKEN");
    }
    // the mock only accepts bodies the generated type can parse
    let Ok(p) = serde_json::from_str::<NFProfile>(&body) else {
        return problem(StatusCode::BAD_REQUEST, "INVALID_BODY");
    };
    let out = serde_json::to_string(&p).unwrap();
    (
        StatusCode::CREATED,
        [
            (header::CONTENT_TYPE, "application/json".to_string()),
            (header::LOCATION, format!("/nnrf-nfm/v1/nf-instances/{id}")),
        ],
        out,
    )
        .into_response()
}

async fn get_profile(Path(id): Path<String>) -> Response {
    match id.as_str() {
        "missing" => problem(StatusCode::NOT_FOUND, "CONTEXT_NOT_FOUND"),
        "moved" => (
            StatusCode::TEMPORARY_REDIRECT,
            [
                (header::CONTENT_TYPE, "application/json".to_string()),
                (header::LOCATION, "http://other.example/nf/1".to_string()),
            ],
            json!({"cause": "REDIRECT"}).to_string(),
        )
            .into_response(),
        _ => (
            [(header::CONTENT_TYPE, "application/json")],
            profile_json(&id).to_string(),
        )
            .into_response(),
    }
}

async fn spawn_nrf() -> String {
    let app = Router::new().route(
        "/nnrf-nfm/v1/nf-instances/{id}",
        get(get_profile).put(put_profile),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

fn client(root: String) -> NnrfNfManagementClient<ReqwestTransport, StaticToken> {
    NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), root)
        .with_auth(StaticToken("token-1".into()))
}

#[tokio::test]
async fn register_then_get_a_profile() {
    let c = client(spawn_nrf().await);
    let profile: NFProfile = serde_json::from_value(profile_json("nf-1")).unwrap();

    match c
        .register_nf_instance("nf-1", &profile, &RegisterNfInstanceOptions::default())
        .await
        .unwrap()
    {
        RegisterNfInstanceResponse::Created201(reply) => {
            assert_eq!(reply.body, profile);
            assert_eq!(
                reply.headers[header::LOCATION],
                "/nnrf-nfm/v1/nf-instances/nf-1"
            );
        }
        other => panic!("expected 201, got {other:?}"),
    }

    match c
        .get_nf_instance("nf-1", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Ok200(reply) => assert_eq!(reply.body.nf_instance_id, "nf-1"),
        other => panic!("expected 200, got {other:?}"),
    }
}

#[tokio::test]
async fn error_statuses_are_collapsed_into_problem_with_decoded_details() {
    let c = client(spawn_nrf().await);
    match c
        .get_nf_instance("missing", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Problem(p) => {
            assert_eq!(p.status, StatusCode::NOT_FOUND);
            let d = p.details.expect("ProblemDetails decoded");
            assert_eq!(d.cause.as_deref(), Some("CONTEXT_NOT_FOUND"));
            assert_eq!(d.status, Some(404));
        }
        other => panic!("expected a problem, got {other:?}"),
    }
}

#[tokio::test]
async fn redirects_are_typed_and_not_followed() {
    let c = client(spawn_nrf().await);
    match c
        .get_nf_instance("moved", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::TemporaryRedirect307(reply) => {
            assert_eq!(reply.headers[header::LOCATION], "http://other.example/nf/1");
            assert_eq!(reply.body.cause.as_deref(), Some("REDIRECT"));
        }
        other => panic!("expected 307, got {other:?}"),
    }
}

#[tokio::test]
async fn without_a_token_the_server_rejects_the_request() {
    let root = spawn_nrf().await;
    let c = NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), root);
    let profile: NFProfile = serde_json::from_value(profile_json("nf-2")).unwrap();
    match c
        .register_nf_instance("nf-2", &profile, &RegisterNfInstanceOptions::default())
        .await
        .unwrap()
    {
        RegisterNfInstanceResponse::Problem(p) => assert_eq!(p.status, StatusCode::UNAUTHORIZED),
        other => panic!("expected 401 problem, got {other:?}"),
    }
}
