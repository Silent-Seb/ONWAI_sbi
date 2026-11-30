//! `Content-Encoding: gzip` (TS 29.500 clause 6.9) through generated code: the operation's `content_encoding`
//! option used to write the header and send the plain JSON, which a producer then failed to gunzip. The client
//! now compresses the body it declares as gzip, and the generated router hands the handler the plain profile.
//!
//! slice-roots: nnrf_nf_management::@client

use std::sync::{Arc, Mutex};

use sbi_base::nnrf_nf_management::client::NnrfNfManagementClient;
use sbi_base::nnrf_nf_management::ops::{RegisterNfInstanceOptions, RegisterNfInstanceResponse};
use sbi_base::nnrf_nf_management::server::{NnrfNfManagementService, router};
use sbi_base::nnrf_nf_management::types::NFProfile;
use sbi_core::client::{Reply, Request, ReqwestTransport, Response, Transport};
use sbi_core::http::{HeaderMap, StatusCode};

fn profile() -> NFProfile {
    serde_json::from_value(serde_json::json!({
        "nfInstanceId": "4947a69a-f61b-4bc1-b9da-47c9c5d14b64",
        "nfType": "AMF", "nfStatus": "REGISTERED", "fqdn": "amf.example.com"
    }))
    .unwrap()
}

#[derive(Default)]
struct Nrf(Mutex<Vec<NFProfile>>);

impl NnrfNfManagementService for Nrf {
    async fn register_nf_instance(
        &self,
        _id: String,
        body: NFProfile,
        _options: RegisterNfInstanceOptions,
    ) -> RegisterNfInstanceResponse {
        self.0.lock().unwrap().push(body.clone());
        RegisterNfInstanceResponse::Created201(Reply {
            headers: HeaderMap::new(),
            body,
        })
    }
}

fn gzip_options() -> RegisterNfInstanceOptions {
    RegisterNfInstanceOptions {
        content_encoding: Some("gzip".into()),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_gzip_registration_reaches_the_handler_as_the_plain_profile() {
    let nrf = Arc::new(Nrf::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = router(nrf.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client =
        NnrfNfManagementClient::new(ReqwestTransport::new().unwrap(), format!("http://{addr}"));
    match client
        .register_nf_instance("nf-1", &profile(), &gzip_options())
        .await
        .unwrap()
    {
        RegisterNfInstanceResponse::Created201(r) => assert_eq!(r.body, profile()),
        other => panic!("{other:?}"),
    }
    assert_eq!(nrf.0.lock().unwrap()[0], profile());
}

/// Keeps what is sent.
#[derive(Default, Clone)]
struct Recorder(Arc<Mutex<Vec<Request>>>);

impl Transport for Recorder {
    async fn send(&self, request: Request) -> sbi_core::Result<Response> {
        self.0.lock().unwrap().push(request);
        Ok(Response {
            status: StatusCode::NO_CONTENT,
            headers: HeaderMap::new(),
            body: Default::default(),
        })
    }
}

#[tokio::test]
async fn the_body_on_the_wire_is_compressed_only_when_asked() {
    let rec = Recorder::default();
    let client = NnrfNfManagementClient::new(rec.clone(), "http://nrf");
    let _ = client
        .register_nf_instance("nf-1", &profile(), &gzip_options())
        .await;
    let _ = client
        .register_nf_instance("nf-1", &profile(), &RegisterNfInstanceOptions::default())
        .await;
    let sent = rec.0.lock().unwrap();
    let packed = sent[0].body.as_ref().unwrap();
    assert_eq!(&packed[..2], &[0x1f, 0x8b], "gzip magic");
    assert_eq!(sent[0].headers["content-encoding"], "gzip");
    let plain = sent[1].body.as_ref().unwrap();
    assert!(plain.starts_with(b"{"), "no header, no compression");
    assert!(sent[1].headers.get("content-encoding").is_none());
}
