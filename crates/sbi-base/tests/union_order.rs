//! `oneOf` members that are told apart only by extra required properties must be tried most-specific first.
//!
//! TS 29.510 `SubscrCond`: `NfTypeCond` requires `nfType`, `NfGroupCond` requires `nfType` and `nfGroupId`
//! (the spec keeps them apart with `not: required: [nfGroupId]`, which is not modelled). An untagged enum
//! that tried `NfTypeCond` first would turn a group subscription into a subscription to every NF of that
//! type and drop `nfGroupId`.
//!
//! slice-roots: nnrf_nf_management::SubscrCond

use sbi_base::nnrf_nf_management::types::SubscrCond;
use serde_json::json;

#[test]
fn group_condition_is_not_read_as_type_condition() {
    let v = json!({"nfType": "UDM", "nfGroupId": "g1"});
    let c: SubscrCond = serde_json::from_value(v.clone()).unwrap();
    assert!(matches!(c, SubscrCond::NfGroupCond(_)), "{c:?}");
    assert_eq!(
        serde_json::to_value(&c).unwrap(),
        v,
        "nfGroupId must survive"
    );
}

#[test]
fn plain_type_condition_still_matches() {
    let v = json!({"nfType": "AMF"});
    let c: SubscrCond = serde_json::from_value(v.clone()).unwrap();
    assert!(matches!(c, SubscrCond::NfTypeCond(_)), "{c:?}");
    assert_eq!(serde_json::to_value(&c).unwrap(), v);
}
