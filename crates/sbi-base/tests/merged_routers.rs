//! A NF offers several services on one port, so it merges their routers. The Nudr data modules
//! (`subscription_data`, `policy_data`, ...) all live under `/nudr-dr/v2`: merging their routers used to panic
//! (`Cannot merge two MethodRouters that both have a fallback`) because each added a route for `{base}/`.
//!
//! slice-roots: subscription_data::@client, policy_data::@client

use std::sync::Arc;

use sbi_base::{policy_data, subscription_data};
use tower::ServiceExt;

struct Sub;
struct Pol;
impl subscription_data::server::SubscriptionDataService for Sub {}
impl policy_data::server::PolicyDataService for Pol {}

async fn status(app: &axum::Router, method: &str, path: &str) -> u16 {
    let req = axum::http::Request::builder()
        .method(method)
        .uri(path)
        .body(axum::body::Body::empty())
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status().as_u16()
}

#[tokio::test]
async fn routers_sharing_a_base_path_merge_and_each_serves_its_own_resources() {
    let app = subscription_data::server::router(Arc::new(Sub))
        .merge(policy_data::server::router(Arc::new(Pol)));
    // both answer (501: the handlers are the defaults), and a path nobody has is still a 404
    assert_eq!(
        status(
            &app,
            "GET",
            "/nudr-dr/v2/subscription-data/imsi-001010000000001/context-data/amf-3gpp-access"
        )
        .await,
        501
    );
    assert_eq!(
        status(
            &app,
            "GET",
            "/nudr-dr/v2/policy-data/ues/imsi-001010000000001/am-data"
        )
        .await,
        501
    );
    assert_eq!(status(&app, "GET", "/nudr-dr/v2/nothing-here").await, 404);
}
