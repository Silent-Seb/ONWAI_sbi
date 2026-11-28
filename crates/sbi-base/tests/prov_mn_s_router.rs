//! TS 28.532 `ProvMnS` has the path `/{className}={id}` (two placeholders in one segment) next to
//! `/{URI-LDN-first-part}`. axum rejects both shapes as they are (the router used to panic when built), so
//! the generated router must capture whole segments and split them itself.
//!
//! slice-roots: prov_mn_s::@client

use std::sync::Arc;

use sbi_base::prov_mn_s::ops::{GetClassNameIdOptions, GetClassNameIdResponse};
use sbi_base::prov_mn_s::server::{ProvMnSService, router};
use sbi_core::client::{Request, ReqwestTransport, Response, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};

struct Mnf;

impl ProvMnSService for Mnf {
    async fn get_class_name_id(
        &self,
        class_name: String,
        id: String,
        _options: GetClassNameIdOptions,
    ) -> GetClassNameIdResponse {
        let body =
            serde_json::to_vec(&serde_json::json!({"className": class_name, "id": id})).unwrap();
        GetClassNameIdResponse::Other(Response {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: body.into(),
        })
    }
}

async fn serve() -> String {
    // building the router is the first check: it used to panic
    let app = router(Arc::new(Mnf));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn class_name_and_id_are_split_from_one_segment() {
    let base = serve().await;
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
