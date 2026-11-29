//! A 307/308 from an NF or SCP carries the target in `Location`; the `RedirectResponse` body (cause,
//! targetScp, …) is optional on the wire. A reply with `Location` and no body must still reach the caller.
//!
//! slice-roots: nnrf_nf_management::@client, nsmf_pdu_session::@client

use sbi_base::nnrf_nf_management::client::NnrfNfManagementClient;
use sbi_base::nnrf_nf_management::ops::{GetNfInstanceOptions, GetNfInstanceResponse};
use sbi_core::client::{Request, Response, Transport};
use sbi_core::http::{HeaderMap, HeaderValue, StatusCode};

struct Redirecting(StatusCode);

impl Transport for Redirecting {
    async fn send(&self, _request: Request) -> sbi_core::Result<Response> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "location",
            HeaderValue::from_static("http://nrf2.example/nnrf-nfm/v1/nf-instances/x"),
        );
        Ok(Response {
            status: self.0,
            headers,
            body: Default::default(),
        })
    }
}

#[tokio::test]
async fn a_307_with_a_location_and_no_body_is_a_redirect_not_a_decode_error() {
    let client = NnrfNfManagementClient::new(
        Redirecting(StatusCode::TEMPORARY_REDIRECT),
        "http://nrf.example",
    );
    let reply = client
        .get_nf_instance("x", &GetNfInstanceOptions::default())
        .await
        .expect("the redirect is an answer, not an error");
    match reply {
        GetNfInstanceResponse::TemporaryRedirect307(r) => {
            assert_eq!(
                r.headers["location"],
                "http://nrf2.example/nnrf-nfm/v1/nf-instances/x"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_308_too() {
    let client = NnrfNfManagementClient::new(
        Redirecting(StatusCode::PERMANENT_REDIRECT),
        "http://nrf.example",
    );
    let reply = client
        .get_nf_instance("x", &GetNfInstanceOptions::default())
        .await
        .unwrap();
    assert!(matches!(
        reply,
        GetNfInstanceResponse::PermanentRedirect308(_)
    ));
}

#[test]
fn a_typed_error_without_a_usable_body_is_an_answer_with_its_status() {
    use sbi_base::nsmf_pdu_session::ops::PostSmContextsResponse;
    // the spec types this 404 as problem+json / multipart/related / json; a bare 404 is none of them
    let bare = Response {
        status: StatusCode::NOT_FOUND,
        headers: HeaderMap::new(),
        body: Default::default(),
    };
    match PostSmContextsResponse::from_response(bare).expect("a status is not a decode error") {
        PostSmContextsResponse::Other(r) => assert_eq!(r.status, StatusCode::NOT_FOUND),
        other => panic!("{other:?}"),
    }
    // the same for the 500 whose problem+json the spec does declare: it decodes into its variant
    let mut headers = HeaderMap::new();
    headers.insert(
        "content-type",
        HeaderValue::from_static("application/problem+json"),
    );
    let problem = Response {
        status: StatusCode::INTERNAL_SERVER_ERROR,
        headers,
        body: br#"{"status":500,"cause":"SYSTEM_FAILURE"}"#.as_slice().into(),
    };
    assert!(!matches!(
        PostSmContextsResponse::from_response(problem).unwrap(),
        PostSmContextsResponse::Other(_)
    ));
}

#[tokio::test]
async fn a_307_with_a_body_that_is_not_json_still_shows_its_location() {
    struct Proxy;
    impl Transport for Proxy {
        async fn send(&self, _request: Request) -> sbi_core::Result<Response> {
            let mut headers = HeaderMap::new();
            headers.insert(
                "location",
                HeaderValue::from_static("http://nrf2.example/x"),
            );
            headers.insert("content-type", HeaderValue::from_static("text/html"));
            Ok(Response {
                status: StatusCode::TEMPORARY_REDIRECT,
                headers,
                body: b"<html>moved</html>".as_slice().into(),
            })
        }
    }
    let client = NnrfNfManagementClient::new(Proxy, "http://nrf.example");
    let reply = client
        .get_nf_instance("x", &GetNfInstanceOptions::default())
        .await
        .expect("a redirect is an answer");
    match reply {
        GetNfInstanceResponse::Other(r) => {
            assert_eq!(r.status, StatusCode::TEMPORARY_REDIRECT);
            assert_eq!(r.headers["location"], "http://nrf2.example/x");
        }
        other => panic!("{other:?}"),
    }
}
