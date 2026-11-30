//! `Nudsf_DataRepository` (TS 29.598) records are `multipart/mixed` messages: a `meta` part (JSON) followed by
//! block parts. The generated code used to take raw bytes and send `Content-Type: multipart/mixed` without
//! the mandatory `boundary`, so no peer could split the body; blocks of any type (`*/*`) were sent with the
//! media range itself as their `Content-Type`.
//!
//! slice-roots: nudsf_data_repository::@client

use std::sync::{Arc, Mutex};

use sbi_core::client::{Reply, Request, ReqwestTransport, Response, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};
use sbi_core::multipart_related::{MultipartRelated, Part};
use sbi_ext::nudsf_data_repository::client::NudsfDataRepositoryClient;
use sbi_ext::nudsf_data_repository::ops::{
    CreateOrModifyRecordOptions, CreateOrModifyRecordResponse, SearchRecordOk200Body,
    SearchRecordOptions, SearchRecordResponse,
};
use sbi_ext::nudsf_data_repository::server::{NudsfDataRepositoryService, router};

fn record() -> MultipartRelated {
    let mut m = MultipartRelated::new(
        Part::new("application/json", r#"{"recordId":"r1"}"#).with_id("meta"),
    );
    m.push(Part::new("application/octet-stream", vec![0u8, 1, 2, 255]).with_id("block1"));
    m
}

/// `Content-Type` and body of a request.
type Sent = (String, Vec<u8>);

/// Remembers every request.
#[derive(Default, Clone)]
struct Recorder(Arc<Mutex<Vec<Sent>>>);

impl Transport for Recorder {
    async fn send(&self, request: Request) -> sbi_core::Result<Response> {
        let ct = request
            .headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        self.0
            .lock()
            .unwrap()
            .push((ct, request.body.map(|b| b.to_vec()).unwrap_or_default()));
        Ok(Response {
            status: StatusCode::NO_CONTENT,
            headers: HeaderMap::new(),
            body: Default::default(),
        })
    }
}

#[tokio::test]
async fn a_record_is_sent_as_multipart_mixed_with_a_boundary() {
    let rec = Recorder::default();
    let client = NudsfDataRepositoryClient::new(rec.clone(), "http://udsf");
    let _ = client
        .create_or_modify_record(
            "realm",
            "storage",
            "r1",
            &record(),
            &CreateOrModifyRecordOptions::default(),
        )
        .await;
    let sent = rec.0.lock().unwrap();
    let (ct, body) = &sent[0];
    assert!(ct.starts_with("multipart/mixed; boundary=\""), "{ct}");
    // RFC 2387 parameters belong to multipart/related only
    assert!(!ct.contains("start=") && !ct.contains("type="), "{ct}");
    assert_eq!(MultipartRelated::decode(ct, body).unwrap(), record());
}

struct Udsf;

impl NudsfDataRepositoryService for Udsf {
    async fn create_or_modify_record(
        &self,
        _realm_id: String,
        _storage_id: String,
        _record_id: String,
        body: MultipartRelated,
        _options: CreateOrModifyRecordOptions,
    ) -> CreateOrModifyRecordResponse {
        assert_eq!(body, record());
        CreateOrModifyRecordResponse::Ok200(Reply {
            headers: HeaderMap::new(),
            body,
        })
    }

    async fn search_record(
        &self,
        _realm_id: String,
        _storage_id: String,
        _options: SearchRecordOptions,
    ) -> SearchRecordResponse {
        SearchRecordResponse::Ok200(Reply {
            headers: HeaderMap::new(),
            body: SearchRecordOk200Body::Multipart(record()),
        })
    }
}

#[tokio::test]
async fn the_generated_router_and_client_exchange_multipart_mixed_records() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = router(Arc::new(Udsf));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client =
        NudsfDataRepositoryClient::new(ReqwestTransport::new().unwrap(), format!("http://{addr}"));

    match client
        .create_or_modify_record(
            "realm",
            "storage",
            "r1",
            &record(),
            &CreateOrModifyRecordOptions::default(),
        )
        .await
        .unwrap()
    {
        CreateOrModifyRecordResponse::Ok200(r) => assert_eq!(r.body, record()),
        other => panic!("{other:?}"),
    }
    match client
        .search_record("realm", "storage", &SearchRecordOptions::default())
        .await
        .unwrap()
    {
        SearchRecordResponse::Ok200(r) => match r.body {
            SearchRecordOk200Body::Multipart(m) => assert_eq!(m, record()),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }

    // what a standard peer sees on the wire
    let raw = ReqwestTransport::new()
        .unwrap()
        .send(Request::new(
            Method::GET,
            format!("http://{addr}/nudsf-dr/v1/realm/storage/records"),
        ))
        .await
        .unwrap();
    let ct = raw.content_type().unwrap();
    assert!(ct.starts_with("multipart/mixed; boundary="), "{ct}");
}
