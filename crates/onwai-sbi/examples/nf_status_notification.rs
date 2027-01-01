//! A callback: the consumer mounts the generated `callback_router`, and the producer (here an NRF) sends the notification with the
//! generated notifier to the URI the consumer gave when it subscribed.
//!
//! ```text
//! cargo run -p onwai-sbi --example nf_status_notification
//! ```

use std::sync::Arc;

use onwai_sbi::base::nnrf_nf_management::client::NnrfNfManagementNotifier;
use onwai_sbi::base::nnrf_nf_management::ops::{OnNfStatusEventOptions, OnNfStatusEventResponse};
use onwai_sbi::base::nnrf_nf_management::server::{NnrfNfManagementNotifications, callback_router};
use onwai_sbi::base::nnrf_nf_management::types::NotificationData;
use onwai_sbi::runtime::client::{Reply, ReqwestTransport};
use onwai_sbi::runtime::http::HeaderMap;
use serde_json::json;
use tokio::sync::mpsc;

/// The consumer hands every notification to the rest of the program.
struct Subscriber(mpsc::UnboundedSender<NotificationData>);

impl NnrfNfManagementNotifications for Subscriber {
    async fn on_nf_status_event(
        &self,
        body: Option<NotificationData>,
        _options: OnNfStatusEventOptions,
    ) -> OnNfStatusEventResponse {
        if let Some(data) = body {
            // the receiver lives as long as the program
            let _ = self.0.send(data);
        }
        OnNfStatusEventResponse::NoContent204(Reply {
            headers: HeaderMap::new(),
            body: (),
        })
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (sender, mut received) = mpsc::unbounded_channel();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    // what the consumer would send as `nfStatusNotificationUri`
    let callback_uri = format!("http://{}/on_nf_status_event", listener.local_addr()?);
    let app = callback_router(Arc::new(Subscriber(sender)));
    tokio::spawn(async move { axum::serve(listener, app).await });
    println!("subscriber listening at {callback_uri}");

    let data: NotificationData = serde_json::from_value(json!({
        "event": "NF_REGISTERED",
        "nfInstanceUri": "http://nrf.example.com/nnrf-nfm/v1/nf-instances/4947a69a-f61b-4bc1-b9da-47c9c5d14b64",
    }))?;
    let notifier = NnrfNfManagementNotifier::new(ReqwestTransport::new()?);
    match notifier
        .on_nf_status_event(&callback_uri, Some(&data), &Default::default())
        .await?
    {
        OnNfStatusEventResponse::NoContent204(_) => println!("producer: 204 No Content"),
        other => return Err(format!("notify: {other:?}").into()),
    }

    let got = received.recv().await.ok_or("no notification arrived")?;
    println!("consumer: {}", json!(got));
    Ok(())
}
