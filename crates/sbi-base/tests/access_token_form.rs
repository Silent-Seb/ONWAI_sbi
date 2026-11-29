//! The access token request of TS 29.510 is an `application/x-www-form-urlencoded` body: scalars are
//! text, `targetNsiList` is repeated pairs, and the PLMN / S-NSSAI properties are JSON text (the spec's
//! `encoding`). A NF that builds the request with the generated client must be understood by a standard
//! NRF, and the generated NRF must understand what other stacks send.
//!
//! slice-roots: nnrf_access_token::@client

use std::sync::{Arc, Mutex};

use sbi_base::nnrf_access_token::client::NnrfAccessTokenClient;
use sbi_base::nnrf_access_token::ops::{AccessTokenRequestOptions, AccessTokenRequestResponse};
use sbi_base::nnrf_access_token::server::{NnrfAccessTokenService, router};
use sbi_base::nnrf_access_token::types::{AccessTokenReq, AccessTokenRsp};
use sbi_core::client::{Reply, ReqwestTransport};
use sbi_core::http::{HeaderMap, StatusCode};
use serde_json::{Value, json};

#[derive(Default)]
struct Nrf {
    seen: Mutex<Vec<AccessTokenReq>>,
}

impl NnrfAccessTokenService for Nrf {
    async fn access_token_request(
        &self,
        body: AccessTokenReq,
        _options: AccessTokenRequestOptions,
    ) -> AccessTokenRequestResponse {
        self.seen.lock().unwrap().push(body);
        let rsp: AccessTokenRsp = serde_json::from_value(json!({
            "access_token": "jws", "token_type": "Bearer", "expires_in": 3600, "scope": "nnrf-disc"
        }))
        .unwrap();
        AccessTokenRequestResponse::Ok200(Reply {
            headers: HeaderMap::new(),
            body: rsp,
        })
    }
}

fn request() -> AccessTokenReq {
    serde_json::from_value(json!({
        "grant_type": "client_credentials",
        "nfInstanceId": "4947a69a-f61b-4bc1-b9da-47c9c5d14b64",
        "nfType": "AMF",
        "targetNfType": "NRF",
        "scope": "nnrf-nfm nnrf-disc",
        "requesterPlmn": {"mcc": "001", "mnc": "01"},
        "requesterSnssaiList": [{"sst": 1}, {"sst": 2, "sd": "000001"}],
        "targetNsiList": ["nsi 1", "nsi&2"]
    }))
    .unwrap()
}

async fn start(nrf: Arc<Nrf>) -> NnrfAccessTokenClient<ReqwestTransport> {
    let app = router(nrf);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    NnrfAccessTokenClient::new(ReqwestTransport::new().unwrap(), format!("http://{addr}"))
}

#[tokio::test]
async fn the_typed_request_reaches_the_generated_nrf_unchanged() {
    let nrf = Arc::new(Nrf::default());
    let client = start(nrf.clone()).await;
    match client
        .access_token_request(&request(), &AccessTokenRequestOptions::default())
        .await
        .unwrap()
    {
        AccessTokenRequestResponse::Ok200(r) => {
            assert_eq!(r.body.access_token, "jws");
            assert_eq!(r.body.expires_in, Some(3600));
        }
        other => panic!("{other:?}"),
    }
    let seen = nrf.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0], request());
}

#[tokio::test]
async fn a_form_written_by_another_stack_is_understood() {
    use tower::ServiceExt;
    let nrf = Arc::new(Nrf::default());
    let app = router(nrf.clone());
    // what a Go or Python client sends: a space as `+`, JSON values percent-encoded, repeated pairs
    let body = "grant_type=client_credentials&nfInstanceId=4947a69a-f61b-4bc1-b9da-47c9c5d14b64\
                &nfType=AMF&scope=nnrf-nfm+nnrf-disc\
                &requesterPlmn=%7B%22mcc%22%3A%22001%22%2C%22mnc%22%3A%2201%22%7D\
                &targetNsiList=only";
    let resp = app
        .oneshot(
            sbi_core::http::Request::builder()
                .method("POST")
                .uri("/oauth2/token")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(axum::body::Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let seen = nrf.seen.lock().unwrap();
    let got: Value = serde_json::to_value(&seen[0]).unwrap();
    assert_eq!(got["scope"], "nnrf-nfm nnrf-disc");
    assert_eq!(got["requesterPlmn"], json!({"mcc": "001", "mnc": "01"}));
    assert_eq!(got["targetNsiList"], json!(["only"]));
}

#[tokio::test]
async fn a_json_body_is_refused_with_415_and_a_broken_form_with_400() {
    use tower::ServiceExt;
    let app = router(Arc::new(Nrf::default()));
    let send = |ct: &'static str, body: &'static str| {
        let app = app.clone();
        async move {
            app.oneshot(
                sbi_core::http::Request::builder()
                    .method("POST")
                    .uri("/oauth2/token")
                    .header("content-type", ct)
                    .body(axum::body::Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
        }
    };
    assert_eq!(
        send("application/json", "{}").await,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
    // `scope` and `nfInstanceId` are required
    assert_eq!(
        send(
            "application/x-www-form-urlencoded",
            "grant_type=client_credentials"
        )
        .await,
        StatusCode::BAD_REQUEST
    );
}
