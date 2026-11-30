//! The data modules of Nudr (`/nudr-dr/v2`) come from several crates and files; a UDR serves all of them
//! from one `Router`. Merging panics when two routers answer the same path or both carry a `{base}/`
//! fallback route.
//!
//! slice-roots: exposure_data::@client, aiot_data::@client

use std::sync::Arc;

use tower::ServiceExt;

struct S;
impl sbi_base::subscription_data::server::SubscriptionDataService for S {}
impl sbi_base::policy_data::server::PolicyDataService for S {}
impl sbi_base::application_data::server::ApplicationDataService for S {}
impl sbi_ext::aiot_data::server::AiotDataService for S {}
impl sbi_ext::exposure_data::server::ExposureDataService for S {}

#[tokio::test]
async fn five_data_modules_share_one_router() {
    let s = Arc::new(S);
    let app = sbi_base::subscription_data::server::router(s.clone())
        .merge(sbi_base::policy_data::server::router(s.clone()))
        .merge(sbi_base::application_data::server::router(s.clone()))
        .merge(sbi_ext::aiot_data::server::router(s.clone()))
        .merge(sbi_ext::exposure_data::server::router(s));
    let req = axum::http::Request::builder()
        .uri("/nudr-dr/v2/nothing-here")
        .body(axum::body::Body::empty())
        .unwrap();
    assert_eq!(app.oneshot(req).await.unwrap().status(), 404);
}
