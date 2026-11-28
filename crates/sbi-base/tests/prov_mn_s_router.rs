//! TS 28.532 `ProvMnS` has the path `/{className}={id}` (two placeholders in one segment) next to
//! `/{URI-LDN-first-part}`. axum rejects both shapes as they are (the router used to panic when built), so
//! the generated router must capture whole segments and split them itself.
//!
//! slice-roots: prov_mn_s::@client

use std::sync::Arc;

use sbi_base::prov_mn_s::client::ProvMnSClient;
use sbi_base::prov_mn_s::ops::{GetClassNameIdOptions, GetClassNameIdResponse};
use sbi_base::prov_mn_s::server::{ProvMnSService, router};
use sbi_core::client::{Request, ReqwestTransport, Response, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};

#[derive(Default)]
struct Mnf {
    seen: std::sync::Mutex<Vec<(String, String)>>,
}

impl ProvMnSService for Mnf {
    async fn get_class_name_id(
        &self,
        class_name: String,
        id: String,
        _options: GetClassNameIdOptions,
    ) -> GetClassNameIdResponse {
        self.seen
            .lock()
            .unwrap()
            .push((class_name.clone(), id.clone()));
        let body =
            serde_json::to_vec(&serde_json::json!({"className": class_name, "id": id})).unwrap();
        GetClassNameIdResponse::Other(Response {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: body.into(),
        })
    }
}

async fn serve(svc: Arc<Mnf>) -> String {
    // building the router is the first check: it used to panic
    let app = router(svc);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn class_name_and_id_are_split_from_one_segment() {
    let base = serve(Arc::default()).await;
    let t = ReqwestTransport::new().unwrap();
    let url = format!("{base}/ProvMnS/v1/first/ManagedElement=1,Foo=a");
    let resp = t.send(Request::new(Method::GET, url)).await.unwrap();
    assert_eq!(resp.status, StatusCode::OK);
    let v: serde_json::Value = resp.json().unwrap();
    assert_eq!(v["className"], "ManagedElement");
    assert_eq!(v["id"], "1,Foo=a");

    // the same shape without `=` is not that resource
    let url = format!("{base}/ProvMnS/v1/first/ManagedElement");
    let resp = t.send(Request::new(Method::GET, url)).await.unwrap();
    assert_eq!(resp.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_client_needs_the_server_variables_of_the_base_path() {
    let svc = Arc::new(Mnf::default());
    let base = serve(svc.clone()).await;
    let client = ProvMnSClient::new(ReqwestTransport::new().unwrap(), base);
    let options = GetClassNameIdOptions::default();

    // `{MnSVersion}` and `{URI-LDN-first-part}` have no usable default: nothing is sent
    let err = client
        .get_class_name_id("ManagedElement", "1", &options)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("MnSVersion"), "{err}");
    assert!(svc.seen.lock().unwrap().is_empty());

    let client = client
        .with_variable("MnSVersion", "v1")
        .with_variable("URI-LDN-first-part", "first");
    // the reply body is not a typed resource, so the call may fail to decode; the request must arrive
    let _ = client
        .get_class_name_id("ManagedElement", "1,Foo=a", &options)
        .await;
    assert_eq!(
        *svc.seen.lock().unwrap(),
        [("ManagedElement".to_string(), "1,Foo=a".to_string())]
    );
}
