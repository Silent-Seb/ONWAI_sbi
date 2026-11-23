//! Runtime semantics of generated types: the serde behaviour promised by `docs/mapping-rules.md`,
//! checked against real 3GPP schemas.
//!
//! `cargo test -p sbi-base` runs this directly. On hosts too small to compile the whole kernel crate,
//! `cargo xtask verify-tests` runs it against a slice holding just the roots listed below.
//!
//! slice-roots: ts29571_common_data::Snssai, ts29571_common_data::PlmnId, ts29571_common_data::PlmnIdRm
//! slice-roots: ts29571_common_data::DnnRm, ts29571_common_data::ProblemDetails, ts29571_common_data::LinksValueSchema
//! slice-roots: nnrf_nf_management::NFType, nnrf_nf_management::NFProfileRegistrationError, nudm_pp::PpData

use sbi_base::nnrf_nf_management::types::{NFProfileRegistrationError, NFType, NFTypeKnown};
use sbi_base::nudm_pp::types::PpData;
use sbi_base::ts29571_common_data::types::{
    DnnRm, LinksValueSchema, PlmnId, PlmnIdRm, ProblemDetails, Snssai,
};
use sbi_core::{ExtEnum, Nullable};
use serde_json::{Value, json};

/// Deserialises `v` into `T` and checks that serialising gives `v` back unchanged.
fn roundtrip<T>(v: Value) -> T
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    let t: T = serde_json::from_value(v.clone()).expect("deserialise");
    assert_eq!(serde_json::to_value(&t).expect("serialise"), v);
    t
}

#[test]
fn optional_members_are_skipped_when_absent() {
    let s: Snssai = roundtrip(json!({"sst": 1}));
    assert_eq!(s.sd, None);
    let s: Snssai = roundtrip(json!({"sst": 1, "sd": "0A0B0C"}));
    assert_eq!(s.sd.as_deref(), Some("0A0B0C"));
    assert!(
        serde_json::from_value::<Snssai>(json!({"sd": "0A0B0C"})).is_err(),
        "sst is required"
    );
}

#[test]
fn nested_required_types() {
    let p: PlmnId = roundtrip(json!({"mcc": "001", "mnc": "01"}));
    assert_eq!(p.mnc, "01");
}

#[test]
fn removable_aliases_accept_null() {
    let null: PlmnIdRm = serde_json::from_value(Value::Null).unwrap();
    assert!(null.is_null());
    let value: PlmnIdRm = serde_json::from_value(json!({"mcc": "001", "mnc": "01"})).unwrap();
    assert_eq!(value.into_option().map(|p| p.mcc), Some("001".to_string()));

    // primitive `type: string, nullable: true` Rm schemas behave the same way
    let null: DnnRm = serde_json::from_value(Value::Null).unwrap();
    assert!(null.is_null());
    let dnn: DnnRm = serde_json::from_value(json!("internet")).unwrap();
    assert_eq!(dnn, Nullable::Value("internet".to_string()));
}

#[test]
fn removable_field_distinguishes_absent_null_and_value() {
    let absent: PpData = roundtrip(json!({}));
    assert!(absent.acs_info.is_none());

    let null: PpData = roundtrip(json!({"acsInfo": null}));
    assert_eq!(null.acs_info, Some(Nullable::Null));

    let value: PpData = roundtrip(json!({"acsInfo": {"acsUrl": "http://acs.example.com"}}));
    let acs = value
        .acs_info
        .and_then(Nullable::into_option)
        .expect("a value");
    assert_eq!(acs.acs_url.as_deref(), Some("http://acs.example.com"));
}

#[test]
fn extensible_enum_tolerates_unknown_values() {
    let known: NFType = roundtrip(json!("AMF"));
    assert_eq!(known, ExtEnum::Known(NFTypeKnown::Amf));
    let unknown: NFType = roundtrip(json!("NF_FROM_A_LATER_RELEASE"));
    assert_eq!(unknown.other(), Some("NF_FROM_A_LATER_RELEASE"));
}

#[test]
fn keyword_and_camel_case_members_are_renamed() {
    let p: ProblemDetails = roundtrip(json!({
        "type": "https://example.com/problems/not-found",
        "title": "Not Found",
        "status": 404,
        "cause": "CONTEXT_NOT_FOUND",
        "invalidParams": [{"param": "/ueId", "reason": "unknown"}],
    }));
    assert_eq!(
        p.type_.as_deref(),
        Some("https://example.com/problems/not-found")
    );
    assert_eq!(p.status, Some(404));
    assert_eq!(p.invalid_params.expect("invalidParams")[0].param, "/ueId");
}

#[test]
fn one_of_becomes_an_untagged_union() {
    match roundtrip::<LinksValueSchema>(json!([{"href": "a"}, {"href": "b"}])) {
        LinksValueSchema::LinkList(l) => assert_eq!(l.len(), 2),
        other => panic!("expected a list, got {other:?}"),
    }
    match roundtrip::<LinksValueSchema>(json!({"href": "a"})) {
        LinksValueSchema::Link(l) => assert_eq!(l.href.as_deref(), Some("a")),
        other => panic!("expected a single link, got {other:?}"),
    }
}

#[test]
fn all_of_members_are_flattened() {
    let e: NFProfileRegistrationError = roundtrip(json!({
        "title": "Bad Request",
        "status": 400,
        "sharedDataIds": ["a", "b"],
    }));
    assert_eq!(e.problem_details.status, Some(400));
    assert_eq!(e.shared_data_id_list.shared_data_ids, ["a", "b"]);
}
