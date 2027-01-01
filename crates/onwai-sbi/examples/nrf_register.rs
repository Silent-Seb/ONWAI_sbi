//! A small NRF and an NF that uses it, in one process: the generated `Nnrf_NFManagement` server trait on one side and the
//! generated client on the other, over HTTP on the loopback interface.
//!
//! ```text
//! cargo run -p onwai-sbi --example nrf_register
//! ```

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use onwai_sbi::base::nnrf_nf_management::client::NnrfNfManagementClient;
use onwai_sbi::base::nnrf_nf_management::ops::{
    DeregisterNfInstanceResponse, GetNfInstanceOptions, GetNfInstanceResponse,
    RegisterNfInstanceOptions, RegisterNfInstanceResponse,
};
use onwai_sbi::base::nnrf_nf_management::server::{NnrfNfManagementService, router};
use onwai_sbi::base::nnrf_nf_management::types::NFProfile;
use onwai_sbi::runtime::client::{ProblemReply, Reply, ReqwestTransport};
use onwai_sbi::runtime::http::{HeaderMap, HeaderValue, StatusCode};
use serde_json::json;

/// The producer. It keeps the profiles in memory and implements two operations; the generated trait answers every other one with
/// `501 Not Implemented`.
#[derive(Default)]
struct Nrf {
    profiles: Mutex<HashMap<String, NFProfile>>,
}

impl NnrfNfManagementService for Nrf {
    async fn register_nf_instance(
        &self,
        nf_instance_id: String,
        body: NFProfile,
        _options: RegisterNfInstanceOptions,
    ) -> RegisterNfInstanceResponse {
        let mut headers = HeaderMap::new();
        let location = format!("/nnrf-nfm/v1/nf-instances/{nf_instance_id}");
        if let Ok(value) = HeaderValue::from_str(&location) {
            headers.insert("location", value);
        }
        self.profiles
            .lock()
            .expect("not poisoned")
            .insert(nf_instance_id, body.clone());
        RegisterNfInstanceResponse::Created201(Reply { headers, body })
    }

    async fn get_nf_instance(
        &self,
        nf_instance_id: String,
        _options: GetNfInstanceOptions,
    ) -> GetNfInstanceResponse {
        let found = self
            .profiles
            .lock()
            .expect("not poisoned")
            .get(&nf_instance_id)
            .cloned();
        match found {
            Some(body) => GetNfInstanceResponse::Ok200(Reply {
                headers: HeaderMap::new(),
                body,
            }),
            // a 3GPP error is `application/problem+json`
            None => GetNfInstanceResponse::Problem(ProblemReply {
                status: StatusCode::NOT_FOUND,
                headers: HeaderMap::new(),
                details: serde_json::from_value(
                    json!({"status": 404, "cause": "CONTEXT_NOT_FOUND"}),
                )
                .ok(),
                body: Default::default(),
            }),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let api_root = format!("http://{}", listener.local_addr()?);
    let app = router(Arc::new(Nrf::default()));
    tokio::spawn(async move { axum::serve(listener, app).await });
    println!("NRF listening on {api_root}");

    let nrf = NnrfNfManagementClient::new(ReqwestTransport::new()?, api_root);
    let profile: NFProfile = serde_json::from_value(json!({
        "nfInstanceId": "4947a69a-f61b-4bc1-b9da-47c9c5d14b64",
        "nfType": "SMF",
        "nfStatus": "REGISTERED",
        "ipv4Addresses": ["192.0.2.7"],
    }))?;
    let id = &profile.nf_instance_id;

    match nrf
        .register_nf_instance(id, &profile, &RegisterNfInstanceOptions::default())
        .await?
    {
        RegisterNfInstanceResponse::Created201(r) => {
            println!("registered at {:?}", r.headers.get("location"));
        }
        other => return Err(format!("register: {other:?}").into()),
    }

    match nrf
        .get_nf_instance(id, &GetNfInstanceOptions::default())
        .await?
    {
        GetNfInstanceResponse::Ok200(r) => println!("read back: {}", json!(r.body)),
        other => return Err(format!("get: {other:?}").into()),
    }

    match nrf
        .get_nf_instance("no-such-instance", &GetNfInstanceOptions::default())
        .await?
    {
        GetNfInstanceResponse::Problem(p) => {
            let cause = p.details.and_then(|d| d.cause);
            println!("unknown instance: {} {cause:?}", p.status);
        }
        other => return Err(format!("get unknown: {other:?}").into()),
    }

    // an operation the producer did not implement
    match nrf.deregister_nf_instance(id).await? {
        DeregisterNfInstanceResponse::Problem(p) => println!("deregister: {}", p.status),
        other => return Err(format!("deregister: {other:?}").into()),
    }
    Ok(())
}
