//! End-to-end: `SbiClient` + `ReqwestTransport` talking to an axum server built from the `server`
//! helpers, over a real loopback socket.

use axum::Router;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use bytes::Bytes;
use http::header::{AUTHORIZATION, CONTENT_TYPE, LOCATION};
use http::{HeaderMap, Method, StatusCode};
use sbi_core::auth::StaticToken;
use sbi_core::client::{Request, ReqwestTransport, SbiClient, Transport};
use sbi_core::multipart_related::{MultipartRelated, Part};
use sbi_core::problem::GenericProblem;
use sbi_core::server::{ProblemResponse, decode_json, json_ok};
use serde_json::{Value, json};

async fn echo(headers: HeaderMap, body: Bytes) -> Result<Response, ProblemResponse> {
    let v: Value = decode_json(&headers, &body)?;
    let auth = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    Ok(json_ok(StatusCode::OK, &json!({ "echo": v, "auth": auth })))
}

async fn redirect() -> Response {
    (
        StatusCode::TEMPORARY_REDIRECT,
        [(LOCATION, "http://other.example/nf/1")],
    )
        .into_response()
}

/// Echoes a multipart/related message back with an extra part appended.
async fn multipart(headers: HeaderMap, body: Bytes) -> Result<Response, ProblemResponse> {
    let ct = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let mut msg = MultipartRelated::decode(ct, &body)
        .map_err(|e| ProblemResponse(GenericProblem::bad_request(e.to_string())))?;
    msg.push(
        Part::new(
            "application/octet-stream",
            Bytes::from_static(b"\x00server\r\n"),
        )
        .with_id("added"),
    );
    let (ct, body) = msg
        .encode("srv-boundary")
        .map_err(|e| GenericProblem::internal(e.to_string()))?;
    Ok(([(CONTENT_TYPE, ct)], body).into_response())
}

async fn spawn_server() -> String {
    let app = Router::new()
        .route("/nf/v1/echo", post(echo))
        .route("/nf/v1/moved", get(redirect))
        .route("/nf/v1/mp", post(multipart));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind loopback");
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn json_round_trip_with_bearer_token() {
    let root = spawn_server().await;
    let client = SbiClient::new(ReqwestTransport::new().unwrap(), root)
        .with_auth(StaticToken("tok-1".into()));
    let req = Request::new(Method::POST, client.url("/nf/v1", "/echo"))
        .json(&json!({"supi": "imsi-001010000000001"}))
        .unwrap();
    let resp = client.execute(req, "nf-scope").await.unwrap();
    assert_eq!(resp.status, StatusCode::OK);
    let v: Value = resp.json().unwrap();
    assert_eq!(v["echo"]["supi"], "imsi-001010000000001");
    assert_eq!(v["auth"], "Bearer tok-1");
}

#[tokio::test]
async fn works_over_h2c_too() {
    let root = spawn_server().await;
    let client = SbiClient::new(ReqwestTransport::h2c().unwrap(), root);
    let req = Request::new(Method::POST, client.url("/nf/v1", "/echo"))
        .json(&json!({"a": 1}))
        .unwrap();
    let resp = client.execute(req, "s").await.unwrap();
    assert_eq!(resp.status, StatusCode::OK);
    assert_eq!(resp.json::<Value>().unwrap()["echo"]["a"], 1);
}

#[tokio::test]
async fn redirects_are_reported_not_followed() {
    let root = spawn_server().await;
    let client = SbiClient::new(ReqwestTransport::new().unwrap(), root);
    let resp = client
        .execute(
            Request::new(Method::GET, client.url("/nf/v1", "/moved")),
            "s",
        )
        .await
        .unwrap();
    assert_eq!(resp.status, StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(resp.location(), Some("http://other.example/nf/1"));
}

#[tokio::test]
async fn problem_details_for_bad_requests() {
    let root = spawn_server().await;
    let client = SbiClient::new(ReqwestTransport::new().unwrap(), root);
    // wrong media type
    let req = Request::new(Method::POST, client.url("/nf/v1", "/echo"))
        .body("text/plain", Bytes::from_static(b"hi"))
        .unwrap();
    let resp = client.execute(req, "s").await.unwrap();
    assert_eq!(resp.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(
        resp.media_type().as_deref(),
        Some("application/problem+json")
    );
    assert_eq!(resp.json::<GenericProblem>().unwrap().status, Some(415));
    // malformed JSON
    let req = Request::new(Method::POST, client.url("/nf/v1", "/echo"))
        .body("application/json", Bytes::from_static(b"{"))
        .unwrap();
    let resp = client.execute(req, "s").await.unwrap();
    assert_eq!(resp.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn multipart_related_round_trip() {
    let root = spawn_server().await;
    let client = SbiClient::new(ReqwestTransport::new().unwrap(), root);
    let mut msg = MultipartRelated::new(
        Part::new("application/json", Bytes::from_static(br#"{"n2":"x"}"#)).with_id("jsonData"),
    );
    msg.push(
        Part::new(
            "application/vnd.3gpp.ngap",
            Bytes::from_static(b"\x01\r\n--\x02\r\n"),
        )
        .with_id("n2"),
    );
    let req = Request::new(Method::POST, client.url("/nf/v1", "/mp"))
        .multipart_related(&msg)
        .unwrap();
    let resp = client.execute(req, "s").await.unwrap();
    assert_eq!(resp.status, StatusCode::OK);
    let back = resp.multipart_related().unwrap();
    assert_eq!(back.parts.len(), 3);
    assert_eq!(back.parts[..2], msg.parts[..]);
    assert_eq!(&back.part("added").unwrap().body[..], b"\x00server\r\n");
}

#[tokio::test]
async fn a_peer_that_never_answers_ends_in_a_transport_error() {
    // accepts the connection and then says nothing
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((s, _)) = listener.accept().await {
            held.push(s);
        }
    });
    let transport = ReqwestTransport::from_builder(
        reqwest::Client::builder().timeout(std::time::Duration::from_millis(300)),
    )
    .unwrap();
    let started = std::time::Instant::now();
    let err = sbi_core::client::Transport::send(
        &transport,
        Request::new(Method::GET, format!("http://{addr}/")),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, sbi_core::Error::Transport(_)), "{err}");
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    // the defaults exist and are finite
    assert!(ReqwestTransport::DEFAULT_TIMEOUT.as_secs() > 0);
}

#[tokio::test]
async fn a_response_over_the_limit_is_refused_not_buffered() {
    use axum::{Router, routing::get};
    // 3 MiB answered with and without a Content-Length (the second is streamed in chunks)
    let sized = || async { vec![b'x'; 3 << 20] };
    let streamed = || async {
        let chunks = (0..3 << 10).map(|_| Ok::<_, std::convert::Infallible>(vec![b'x'; 1 << 10]));
        axum::body::Body::from_stream(futures_util::stream::iter(chunks))
    };
    let app = Router::new()
        .route("/sized", get(sized))
        .route("/streamed", get(streamed));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let small = ReqwestTransport::new()
        .unwrap()
        .with_max_response_body(1 << 20);
    for path in ["sized", "streamed"] {
        let url = format!("http://{addr}/{path}");
        let err = small
            .send(Request::new(sbi_core::http::Method::GET, url.clone()))
            .await
            .unwrap_err();
        assert!(
            matches!(err, sbi_core::Error::ResponseTooLarge { limit: 1_048_576 }),
            "{path}: {err}"
        );
        // under the default limit the same answer arrives whole
        let ok = ReqwestTransport::new()
            .unwrap()
            .send(Request::new(sbi_core::http::Method::GET, url))
            .await
            .unwrap();
        assert_eq!(ok.body.len(), 3 << 20, "{path}");
    }
}

#[tokio::test]
async fn a_gzip_answer_is_decompressed_and_an_unknown_coding_is_an_error() {
    use std::io::Write;
    let plain = br#"{"nfType":"AMF"}"#;
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(plain).unwrap();
    let gz = e.finish().unwrap();
    let app = Router::new()
        .route(
            "/gz",
            get(move || {
                let gz = gz.clone();
                async move {
                    (
                        [
                            (CONTENT_TYPE, "application/json"),
                            (http::header::CONTENT_ENCODING, "gzip"),
                        ],
                        gz,
                    )
                }
            }),
        )
        .route(
            "/br",
            get(|| async { ([(http::header::CONTENT_ENCODING, "br")], b"opaque".to_vec()) }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let t = ReqwestTransport::new().unwrap();
    let r = t
        .send(Request::new(
            sbi_core::http::Method::GET,
            format!("http://{addr}/gz"),
        ))
        .await
        .unwrap();
    assert_eq!(&r.body[..], plain);
    assert!(!r.headers.contains_key(http::header::CONTENT_ENCODING));
    let err = t
        .send(Request::new(
            sbi_core::http::Method::GET,
            format!("http://{addr}/br"),
        ))
        .await
        .unwrap_err();
    assert!(matches!(err, sbi_core::Error::ContentEncoding(_)), "{err}");
}
