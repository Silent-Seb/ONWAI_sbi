//! A service implemented against the generated `Nnrf_NFManagement` server trait, mounted with the
//! generated router and called through the generated client: both sides come from the same spec, so
//! this checks that parsing and encoding agree.
//!
//! slice-roots: nnrf_nf_management::@client

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use sbi_base::nnrf_nf_management::client::NnrfNfManagementClient;
use sbi_base::nnrf_nf_management::ops::{
    GetNfInstanceOptions, GetNfInstanceResponse, RegisterNfInstanceOptions,
    RegisterNfInstanceResponse,
};
use sbi_base::nnrf_nf_management::server::{NnrfNfManagementService, router, router_with};
use sbi_base::nnrf_nf_management::types::NFProfile;
use sbi_core::auth::StaticToken;
use sbi_core::client::{ProblemReply, ReqwestTransport};
use sbi_core::http::{HeaderMap, HeaderValue, StatusCode};
use sbi_core::problem::GenericProblem;
use sbi_core::serve::ScopeAuthorizer;
use serde_json::{Value, json};

/// A toy NRF: stores registered profiles. Everything else keeps its default (`501`).
#[derive(Default)]
struct Nrf {
    profiles: Mutex<HashMap<String, NFProfile>>,
}

impl NnrfNfManagementService for Nrf {
    async fn register_nf_instance(
        &self,
        nf_instance_id: String,
        body: NFProfile,
        _options: RegisterNfInstanceOptions,
    ) -> RegisterNfInstanceResponse {
        self.profiles
            .lock()
            .unwrap()
            .insert(nf_instance_id.clone(), body.clone());
        let mut headers = HeaderMap::new();
        headers.insert(
            "location",
            HeaderValue::from_str(&format!("/nnrf-nfm/v1/nf-instances/{nf_instance_id}")).unwrap(),
        );
        RegisterNfInstanceResponse::Created201(sbi_core::client::Reply { headers, body })
    }

    async fn get_nf_instance(
        &self,
        nf_instance_id: String,
        options: GetNfInstanceOptions,
    ) -> GetNfInstanceResponse {
        match self.profiles.lock().unwrap().get(&nf_instance_id) {
            Some(p) => {
                // echo what the server saw in the query string, to prove it was parsed
                let mut headers = HeaderMap::new();
                let seen = options.requester_features.unwrap_or_default();
                headers.insert("x-seen-features", HeaderValue::from_str(&seen).unwrap());
                GetNfInstanceResponse::Ok200(sbi_core::client::Reply {
                    headers,
                    body: p.clone(),
                })
            }
            None => GetNfInstanceResponse::Problem(ProblemReply {
                status: StatusCode::NOT_FOUND,
                headers: HeaderMap::new(),
                details: Some(
                    serde_json::from_value(
                        json!({"title": "not found", "status": 404, "cause": "CONTEXT_NOT_FOUND"}),
                    )
                    .unwrap(),
                ),
                body: Default::default(),
            }),
        }
    }
}

async fn start() -> NnrfNfManagementClient<ReqwestTransport> {
    let app = router(Arc::new(Nrf::default()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), format!("http://{addr}"))
}

fn profile(id: &str) -> NFProfile {
    let v: Value = json!({"nfInstanceId": id, "nfType": "SMF", "nfStatus": "REGISTERED", "ipv4Addresses": ["10.0.0.7"]});
    serde_json::from_value(v).unwrap()
}

#[tokio::test]
async fn register_then_read_back_through_generated_client_and_server() {
    let client = start().await;
    let p = profile("4947a69a-f61b-4bc1-b9da-47c9c5d14b64");

    match client
        .register_nf_instance(&p.nf_instance_id, &p, &RegisterNfInstanceOptions::default())
        .await
        .unwrap()
    {
        RegisterNfInstanceResponse::Created201(r) => {
            assert_eq!(r.body, p);
            assert_eq!(
                r.headers["location"],
                format!("/nnrf-nfm/v1/nf-instances/{}", p.nf_instance_id)
            );
        }
        other => panic!("expected 201, got {other:?}"),
    }

    // `..Default::default()` keeps this compiling if the spec adds query parameters
    #[allow(clippy::needless_update)]
    let options = GetNfInstanceOptions {
        requester_features: Some("abc".into()),
        ..Default::default()
    };
    match client
        .get_nf_instance(&p.nf_instance_id, &options)
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Ok200(r) => {
            assert_eq!(
                r.body, p,
                "body survives encode -> wire -> decode on both sides"
            );
            assert_eq!(
                r.headers["x-seen-features"], "abc",
                "query parameter reached the handler"
            );
        }
        other => panic!("expected 200, got {other:?}"),
    }
}

#[tokio::test]
async fn handler_chosen_problem_details_round_trip() {
    let client = start().await;
    match client
        .get_nf_instance("unknown", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Problem(p) => {
            assert_eq!(p.status, StatusCode::NOT_FOUND);
            assert_eq!(
                p.details.unwrap().cause.as_deref(),
                Some("CONTEXT_NOT_FOUND")
            );
        }
        other => panic!("expected a problem, got {other:?}"),
    }
}

#[tokio::test]
async fn unimplemented_operations_answer_501() {
    let client = start().await;
    match client.deregister_nf_instance("x").await.unwrap() {
        sbi_base::nnrf_nf_management::ops::DeregisterNfInstanceResponse::Problem(p) => {
            assert_eq!(p.status, StatusCode::NOT_IMPLEMENTED);
            assert_eq!(p.details.unwrap().status, Some(501));
        }
        other => panic!("expected 501, got {other:?}"),
    }
}

/// Requires a bearer token and remembers the scope alternatives the generated router offers.
#[derive(Default)]
struct RequireToken {
    offered: Arc<Mutex<Vec<Vec<Vec<String>>>>>,
}

impl ScopeAuthorizer for RequireToken {
    fn authorize(
        &self,
        headers: &HeaderMap,
        alternatives: &[&[&str]],
    ) -> Result<(), GenericProblem> {
        self.offered.lock().unwrap().push(
            alternatives
                .iter()
                .map(|a| a.iter().map(|s| s.to_string()).collect())
                .collect(),
        );
        if headers.contains_key("authorization") {
            Ok(())
        } else {
            Err(GenericProblem::new(401, "Unauthorized").cause("NO_TOKEN"))
        }
    }
}

#[tokio::test]
async fn the_authorizer_guards_every_operation_and_sees_the_specs_scopes() {
    let authorizer = RequireToken::default();
    let offered = authorizer.offered.clone();
    let app = router_with(Arc::new(Nrf::default()), authorizer);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    // without a token the handler is never reached
    let anonymous = NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), root.clone());
    match anonymous
        .get_nf_instance("x", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Problem(p) => assert_eq!(p.status, StatusCode::UNAUTHORIZED),
        other => panic!("expected 401, got {other:?}"),
    }

    // with a token the request is served (404 comes from the handler itself)
    let authorised = NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), root)
        .with_auth(StaticToken("t".into()));
    match authorised
        .get_nf_instance("x", &GetNfInstanceOptions::default())
        .await
        .unwrap()
    {
        GetNfInstanceResponse::Problem(p) => assert_eq!(p.status, StatusCode::NOT_FOUND),
        other => panic!("expected the handler's 404, got {other:?}"),
    }

    // the NRF spec accepts `nnrf-nfm` (and `nnrf-nfm:nf-instances:read` for reads)
    let seen = offered.lock().unwrap();
    assert!(
        seen.iter()
            .all(|alts| alts.iter().any(|a| a.contains(&"nnrf-nfm".to_string()))),
        "{seen:?}"
    );
}
