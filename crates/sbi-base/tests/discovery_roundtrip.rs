//! `Nnrf_NFDiscovery`: query parameters of every kind (enums, CSV arrays, JSON-valued objects and arrays)
//! survive generated client → wire → generated server unchanged, and malformed queries are rejected with a
//! 400 before the handler runs.
//!
//! slice-roots: nnrf_nf_discovery::@client

use std::sync::{Arc, Mutex};

use sbi_base::nnrf_nf_discovery::client::NnrfNfDiscoveryClient;
use sbi_base::nnrf_nf_discovery::ops::{SearchNfInstancesOptions, SearchNfInstancesResponse};
use sbi_base::nnrf_nf_discovery::server::{NnrfNfDiscoveryService, router};
use sbi_base::nnrf_nf_management::types::NFType;
use sbi_core::client::{Reply, Request, ReqwestTransport, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};
use serde_json::{from_value, json};

#[derive(Default)]
struct Nrf {
    /// `(target, requester, options)` as the handler received them, rendered with `Debug`.
    calls: Mutex<Vec<(String, String, String)>>,
}

impl NnrfNfDiscoveryService for Nrf {
    async fn search_nf_instances(
        &self,
        target_nf_type: NFType,
        requester_nf_type: NFType,
        options: SearchNfInstancesOptions,
    ) -> SearchNfInstancesResponse {
        self.calls.lock().unwrap().push((
            format!("{target_nf_type:?}"),
            format!("{requester_nf_type:?}"),
            format!("{options:?}"),
        ));
        let body = from_value(json!({"validityPeriod": 60, "nfInstances": []})).unwrap();
        SearchNfInstancesResponse::Ok200(Reply {
            headers: HeaderMap::new(),
            body,
        })
    }
}

async fn start() -> (Arc<Nrf>, String) {
    let nrf = Arc::new(Nrf::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let app = router(nrf.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (nrf, root)
}

fn nf(name: &str) -> NFType {
    from_value(json!(name)).unwrap()
}

#[tokio::test]
async fn every_kind_of_query_parameter_round_trips() {
    let (nrf, root) = start().await;
    let client = NnrfNfDiscoveryClient::new(ReqwestTransport::new().unwrap(), root);

    let options = SearchNfInstancesOptions {
        service_names: Some(from_value(json!(["namf-comm", "namf-evts"])).unwrap()),
        preferred_collocated_nf_types: Some(from_value(json!(["UPF", "SMF"])).unwrap()),
        snssais: Some(vec![from_value(json!({"sst": 1, "sd": "010203"})).unwrap()]),
        tai: Some(
            from_value(json!({"plmnId": {"mcc": "001", "mnc": "01"}, "tac": "000001"})).unwrap(),
        ),
        dnn: Some("internet".into()),
        ..Default::default()
    };
    match client
        .search_nf_instances(&nf("AMF"), &nf("SMF"), &options)
        .await
        .unwrap()
    {
        SearchNfInstancesResponse::Ok200(r) => assert_eq!(r.body.validity_period, 60),
        other => panic!("expected 200, got {other:?}"),
    }

    let calls = nrf.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let (target, requester, got) = &calls[0];
    assert_eq!(target, &format!("{:?}", nf("AMF")));
    assert_eq!(requester, &format!("{:?}", nf("SMF")));
    assert_eq!(
        got,
        &format!("{options:?}"),
        "the handler saw exactly the options the client sent"
    );
}

#[tokio::test]
async fn malformed_queries_never_reach_the_handler() {
    let (nrf, root) = start().await;
    let transport = ReqwestTransport::new().unwrap();
    let base = format!("{root}/nnrf-disc/v1/nf-instances");

    // required parameters missing
    let resp = transport
        .send(Request::new(Method::GET, base.clone()))
        .await
        .unwrap();
    assert_eq!(resp.status, StatusCode::BAD_REQUEST);
    // a JSON-valued parameter that is not JSON
    let resp = transport
        .send(Request::new(
            Method::GET,
            format!("{base}?target-nf-type=AMF&requester-nf-type=SMF&tai=not-json"),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status, StatusCode::BAD_REQUEST);
    assert!(nrf.calls.lock().unwrap().is_empty());

    // unknown NF types are accepted (extensible enum), so a *valid* request still works
    let resp = transport
        .send(Request::new(
            Method::GET,
            format!("{base}?target-nf-type=NF_FROM_THE_FUTURE&requester-nf-type=SMF"),
        ))
        .await
        .unwrap();
    assert_eq!(resp.status, StatusCode::OK);
    assert_eq!(nrf.calls.lock().unwrap().len(), 1);
}
