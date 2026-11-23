//! Callbacks (notifications): the producer-side `…Notifier` posts to a URI the consumer supplied and the
//! consumer-side `…Notifications` trait receives it through `callback_router`.
//!
//! slice-roots: nnrf_nf_management::@client

use std::sync::{Arc, Mutex};

use sbi_base::nnrf_nf_management::client::NnrfNfManagementNotifier;
use sbi_base::nnrf_nf_management::ops::{OnNfStatusEventOptions, OnNfStatusEventResponse};
use sbi_base::nnrf_nf_management::server::{NnrfNfManagementNotifications, callback_router};
use sbi_base::nnrf_nf_management::types::NotificationData;
use sbi_core::client::{Reply, ReqwestTransport};
use sbi_core::http::{HeaderMap, StatusCode};
use serde_json::json;

#[derive(Default)]
struct Subscriber {
    seen: Mutex<Vec<NotificationData>>,
}

impl NnrfNfManagementNotifications for Subscriber {
    async fn on_nf_status_event(
        &self,
        body: Option<NotificationData>,
        _options: OnNfStatusEventOptions,
    ) -> OnNfStatusEventResponse {
        if let Some(b) = body {
            self.seen.lock().unwrap().push(b);
        }
        OnNfStatusEventResponse::NoContent204(Reply {
            headers: HeaderMap::new(),
            body: (),
        })
    }
}

fn notification() -> NotificationData {
    serde_json::from_value(json!({
        "event": "NF_REGISTERED",
        "nfInstanceUri": "http://nrf.example.com/nnrf-nfm/v1/nf-instances/4947a69a-f61b-4bc1-b9da-47c9c5d14b64",
    }))
    .expect("a valid NotificationData")
}

async fn serve(subscriber: Arc<Subscriber>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = callback_router(subscriber);
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}

#[tokio::test]
async fn a_notification_reaches_the_subscriber() {
    let subscriber = Arc::new(Subscriber::default());
    let root = serve(subscriber.clone()).await;
    // the subscriber told the NRF this URI in `nfStatusNotificationUri`
    let callback_uri = format!("{root}/on_nf_status_event");

    let notifier = NnrfNfManagementNotifier::new(ReqwestTransport::new().unwrap());
    let data = notification();
    match notifier
        .on_nf_status_event(&callback_uri, Some(&data), &Default::default())
        .await
        .unwrap()
    {
        OnNfStatusEventResponse::NoContent204(_) => {}
        other => panic!("expected 204, got {other:?}"),
    }
    assert_eq!(*subscriber.seen.lock().unwrap(), vec![data]);
}

#[tokio::test]
async fn an_unknown_callback_path_is_a_404_not_a_crash() {
    let root = serve(Arc::new(Subscriber::default())).await;
    let notifier = NnrfNfManagementNotifier::new(ReqwestTransport::new().unwrap());
    let data = notification();
    match notifier
        .on_nf_status_event(&format!("{root}/nope"), Some(&data), &Default::default())
        .await
        .unwrap()
    {
        OnNfStatusEventResponse::Problem(p) => assert_eq!(p.status, StatusCode::NOT_FOUND),
        other => panic!("expected a 404 problem, got {other:?}"),
    }
}
