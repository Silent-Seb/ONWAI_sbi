//! TS 29.507 fixes the path of two PCF notifications after the URI the AMF registered
//! (`{$request.body#/notificationUri}/update`, `…/terminate`). A standard PCF posts there, so the
//! consumer's `callback_router` must listen on exactly those paths, and the generated notifier must add
//! them to the registered URI.
//!
//! slice-roots: npcf_am_policy_control::@client

use std::sync::{Arc, Mutex};

use sbi_base::npcf_am_policy_control::client::NpcfAmPolicyControlNotifier;
use sbi_base::npcf_am_policy_control::ops::PolicyUpdateNotificationResponse;
use sbi_base::npcf_am_policy_control::server::{NpcfAmPolicyControlNotifications, callback_router};
use sbi_base::npcf_am_policy_control::types::PolicyUpdate;
use sbi_core::client::{Reply, Request, ReqwestTransport, Transport};
use sbi_core::http::{HeaderMap, Method, StatusCode};

#[derive(Default)]
struct Amf {
    updates: Mutex<Vec<String>>,
}

impl NpcfAmPolicyControlNotifications for Amf {
    async fn policy_update_notification(
        &self,
        body: PolicyUpdate,
    ) -> PolicyUpdateNotificationResponse {
        self.updates.lock().unwrap().push(body.resource_uri);
        PolicyUpdateNotificationResponse::NoContent204(Reply {
            headers: HeaderMap::new(),
            body: (),
        })
    }
}

async fn serve(amf: Arc<Amf>) -> String {
    // the AMF mounts the receiver under its own prefix and registers that prefix as `notificationUri`
    let app = sbi_core::server::Router::new().nest("/amf/pcf-cb", callback_router(amf));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}/amf/pcf-cb")
}

fn update() -> PolicyUpdate {
    serde_json::from_value(serde_json::json!({"resourceUri": "http://pcf/policies/1"})).unwrap()
}

#[tokio::test]
async fn a_standard_pcf_posts_to_the_registered_uri_plus_update() {
    let amf = Arc::new(Amf::default());
    let notification_uri = serve(amf.clone()).await;
    let t = ReqwestTransport::new().unwrap();
    let req = Request::new(Method::POST, format!("{notification_uri}/update"))
        .json_as("application/json", &update())
        .unwrap();
    let resp = t.send(req).await.unwrap();
    assert_eq!(resp.status, StatusCode::NO_CONTENT);
    // the operation-name route is not what a standard PCF knows
    let req = Request::new(
        Method::POST,
        format!("{notification_uri}/policy_update_notification"),
    );
    assert_eq!(t.send(req).await.unwrap().status, StatusCode::NOT_FOUND);
    assert_eq!(*amf.updates.lock().unwrap(), ["http://pcf/policies/1"]);
}

#[tokio::test]
async fn the_generated_notifier_adds_the_path_the_spec_fixes() {
    let amf = Arc::new(Amf::default());
    let notification_uri = serve(amf.clone()).await;
    let notifier = NpcfAmPolicyControlNotifier::new(ReqwestTransport::new().unwrap());
    // the value of `notificationUri`, with or without a trailing slash
    for uri in [notification_uri.clone(), format!("{notification_uri}/")] {
        match notifier
            .policy_update_notification(&uri, &update())
            .await
            .unwrap()
        {
            PolicyUpdateNotificationResponse::NoContent204(_) => {}
            other => panic!("expected 204, got {other:?}"),
        }
    }
    assert_eq!(amf.updates.lock().unwrap().len(), 2);
}
