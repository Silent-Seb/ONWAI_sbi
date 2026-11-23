//! `multipart/related` request *and* response through generated code (`Nnef_SMService`, in `sbi-ext`): a JSON
//! root part plus a binary part whose bytes look like MIME framing must arrive byte-for-byte.
//!
//! slice-roots: nnef_sm_service::@client

use std::sync::Arc;

use sbi_core::client::{Reply, ReqwestTransport};
use sbi_core::http::HeaderMap;
use sbi_core::multipart_related::{MultipartRelated, Part};
use sbi_ext::nnef_sm_service::client::NnefSmServiceClient;
use sbi_ext::nnef_sm_service::ops::SendSmsResponse;
use sbi_ext::nnef_sm_service::server::{NnefSmServiceService, router};

/// Acknowledges every SMS: a JSON report naming the SUPI and part count, then the binary parts echoed back.
struct Nef;

impl NnefSmServiceService for Nef {
    async fn send_sms(&self, supi: String, body: MultipartRelated) -> SendSmsResponse {
        let report = format!(r#"{{"supi":"{supi}","parts":{}}}"#, body.parts.len());
        let mut reply =
            MultipartRelated::new(Part::new("application/json", report).with_id("report"));
        for p in body.parts.iter().skip(1) {
            reply.push(p.clone());
        }
        SendSmsResponse::Ok200(Reply {
            headers: HeaderMap::new(),
            body: reply,
        })
    }
}

#[tokio::test]
async fn binary_parts_survive_both_directions() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let app = router(Arc::new(Nef));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = NnefSmServiceClient::new(ReqwestTransport::new().unwrap(), root);

    // bytes that resemble MIME framing: CRLFs, dashes, an almost-boundary
    let sms: &[u8] = b"\x07\x91\r\n--almost-a-boundary\r\n\xff--\r\n\x00";
    let mut request = MultipartRelated::new(
        Part::new("application/json", r#"{"smsPayload":{"contentId":"sms"}}"#).with_id("jsonData"),
    );
    request.push(Part::new("application/vnd.3gpp.sms", sms.to_vec()).with_id("sms"));

    match client
        .send_sms("imsi-001010000000001", &request)
        .await
        .unwrap()
    {
        SendSmsResponse::Ok200(reply) => {
            let report: serde_json::Value =
                serde_json::from_slice(&reply.body.root().unwrap().body).unwrap();
            assert_eq!(report["supi"], "imsi-001010000000001");
            assert_eq!(report["parts"], 2);
            assert_eq!(&reply.body.part("sms").expect("echoed part").body[..], sms);
        }
        other => panic!("expected 200, got {other:?}"),
    }
}

#[tokio::test]
async fn a_body_that_is_not_multipart_is_rejected_with_a_problem() {
    use sbi_core::client::{Request, Transport};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let app = router(Arc::new(Nef));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let url = format!("{root}/nnef-smservice/v1/sm-contexts/imsi-1/sendsms");
    let req = Request::new(sbi_core::http::Method::POST, url)
        .body("application/json", &b"{}"[..])
        .unwrap();
    let resp = ReqwestTransport::new().unwrap().send(req).await.unwrap();
    assert_eq!(
        resp.status.as_u16(),
        400,
        "a JSON body where multipart/related is required"
    );
}
