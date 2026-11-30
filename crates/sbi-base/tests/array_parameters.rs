//! A parameter whose schema is an array (`DatasetNames`, `SharedDataIds`) is written the OpenAPI way:
//! `dataset-names=AM,SMF_SEL` (query, `style: form`, `explode: false`) and `/shared-data/a,b` (path,
//! `style: simple`). The generated code used to send the JSON text of the array (`["AM","SMF_SEL"]`), which
//! no other stack understands, because the schema was a `$ref` to an array alias instead of the array.
//!
//! slice-roots: nudm_sdm::@client

use std::sync::{Arc, Mutex};

use sbi_base::nudm_sdm::client::NudmSdmClient;
use sbi_base::nudm_sdm::ops::{
    GetDataSetsOptions, GetDataSetsResponse, GetIndividualSharedDataOptions,
    GetIndividualSharedDataResponse,
};
use sbi_base::nudm_sdm::server::{NudmSdmService, router};
use sbi_base::nudm_sdm::types::{DatasetNames, SharedDataIds};
use sbi_core::client::{Request, ReqwestTransport, Response, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};

/// Records the URL of every request and answers `204`.
#[derive(Default, Clone)]
struct Recorder(Arc<Mutex<Vec<String>>>);

impl Transport for Recorder {
    async fn send(&self, request: Request) -> sbi_core::Result<Response> {
        self.0.lock().unwrap().push(request.url);
        Ok(Response {
            status: StatusCode::NO_CONTENT,
            headers: HeaderMap::new(),
            body: Default::default(),
        })
    }
}

fn names() -> DatasetNames {
    serde_json::from_value(serde_json::json!(["AM", "SMF_SEL"])).unwrap()
}

fn ids() -> SharedDataIds {
    serde_json::from_value(serde_json::json!(["shared-1", "shared-2"])).unwrap()
}

#[tokio::test]
async fn the_client_writes_arrays_as_comma_separated_lists() {
    let rec = Recorder::default();
    let client = NudmSdmClient::new(rec.clone(), "http://udm");
    let _ = client
        .get_data_sets(
            "imsi-001010000000001",
            &names(),
            &GetDataSetsOptions::default(),
        )
        .await;
    let _ = client
        .get_individual_shared_data(&ids(), &GetIndividualSharedDataOptions::default())
        .await;
    let urls = rec.0.lock().unwrap();
    assert!(
        urls[0].ends_with("/imsi-001010000000001?dataset-names=AM,SMF_SEL"),
        "{}",
        urls[0]
    );
    assert!(
        urls[1].ends_with("/shared-data/shared-1,shared-2"),
        "{}",
        urls[1]
    );
}

#[derive(Default)]
struct Udm {
    names: Mutex<Vec<DatasetNames>>,
    ids: Mutex<Vec<SharedDataIds>>,
}

impl NudmSdmService for Udm {
    async fn get_data_sets(
        &self,
        _supi: String,
        dataset_names: DatasetNames,
        _options: GetDataSetsOptions,
    ) -> GetDataSetsResponse {
        self.names.lock().unwrap().push(dataset_names);
        GetDataSetsResponse::Other(sbi_core::serve::empty_reply(204, HeaderMap::new()))
    }

    async fn get_individual_shared_data(
        &self,
        shared_data_id: SharedDataIds,
        _options: GetIndividualSharedDataOptions,
    ) -> GetIndividualSharedDataResponse {
        self.ids.lock().unwrap().push(shared_data_id);
        GetIndividualSharedDataResponse::Other(sbi_core::serve::empty_reply(204, HeaderMap::new()))
    }
}

async fn start(udm: Arc<Udm>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = router(udm);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn the_router_reads_what_other_stacks_send() {
    let udm = Arc::new(Udm::default());
    let root = start(udm.clone()).await;
    let http = ReqwestTransport::new().unwrap();
    let status = |url: String| {
        let http = http.clone();
        async move {
            http.send(Request::new(Method::GET, url))
                .await
                .unwrap()
                .status
        }
    };
    let a = status(format!(
        "{root}/nudm-sdm/v2/imsi-001010000000001?dataset-names=AM,SMF_SEL"
    ))
    .await;
    assert_eq!(a, 204);
    let b = status(format!("{root}/nudm-sdm/v2/shared-data/shared-1,shared-2")).await;
    assert_eq!(b, 204);
    // some stacks escape the delimiter; a server reads both
    let c = status(format!(
        "{root}/nudm-sdm/v2/imsi-001010000000001?dataset-names=AM%2CSMF_SEL"
    ))
    .await;
    assert_eq!(c, 204);
    assert_eq!(udm.names.lock().unwrap()[1], names());
    assert_eq!(udm.names.lock().unwrap()[0], names());
    assert_eq!(udm.ids.lock().unwrap()[0], ids());
}

#[tokio::test]
async fn our_client_and_router_agree() {
    let udm = Arc::new(Udm::default());
    let root = start(udm.clone()).await;
    let client = NudmSdmClient::new(ReqwestTransport::new().unwrap(), root);
    client
        .get_data_sets(
            "imsi-001010000000001",
            &names(),
            &GetDataSetsOptions::default(),
        )
        .await
        .unwrap();
    client
        .get_individual_shared_data(&ids(), &GetIndividualSharedDataOptions::default())
        .await
        .unwrap();
    assert_eq!(udm.names.lock().unwrap()[0], names());
    assert_eq!(udm.ids.lock().unwrap()[0], ids());
}
