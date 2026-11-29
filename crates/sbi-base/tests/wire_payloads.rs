//! Payloads written the way core-network implementations put them on the wire (names, enum values and
//! shapes as seen from open-source 5GC stacks) go through the generated types and come back unchanged,
//! and the forward-compatibility rules of TS 29.500 hold: an unknown property is ignored, an unknown
//! value of an extensible enumeration is kept.
//!
//! slice-roots: nnrf_nf_management::NFProfile, nnrf_nf_management::SubscriptionData
//! slice-roots: nnrf_nf_management::NotificationData, nudm_ueau::AuthenticationInfoResult
//! slice-roots: nsmf_pdu_session::SmContextCreateData, nudm_sdm::AccessAndMobilitySubscriptionData
//! slice-roots: ts29571_common_data::ProblemDetails, nnrf_nf_management::SelectionConditions
//! slice-roots: npcf_sm_policy_control::PccRule, npcf_sm_policy_control::ChargingData
//! slice-roots: generic_nrm::NrmRoot, nudm_sdm::ImmediateReport, ts26532_common_data::DataReportingCondition

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn roundtrip<T: Serialize + DeserializeOwned>(wire: Value) -> T {
    let typed: T = serde_json::from_value(wire.clone())
        .unwrap_or_else(|e| panic!("{e}\nwhile reading {wire:#}"));
    assert_eq!(serde_json::to_value(&typed).unwrap(), wire);
    typed
}

#[test]
fn an_amf_registers_with_the_nrf() {
    let _: sbi_base::nnrf_nf_management::types::NFProfile = roundtrip(json!({
        "nfInstanceId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
        "nfType": "AMF",
        "nfStatus": "REGISTERED",
        "heartBeatTimer": 10,
        "ipv4Addresses": ["127.0.0.5"],
        "allowedNfTypes": ["SCP", "SMF", "AUSF"],
        "priority": 0,
        "capacity": 100,
        "load": 0,
        "amfInfo": {
            "amfSetId": "1",
            "amfRegionId": "2",
            "guamiList": [{"plmnId": {"mcc": "999", "mnc": "70"}, "amfId": "020040"}],
            "taiList": [{"plmnId": {"mcc": "999", "mnc": "70"}, "tac": "000001"}]
        },
        "nfServices": [{
            "serviceInstanceId": "0",
            "serviceName": "namf-comm",
            "versions": [{"apiVersionInUri": "v1", "apiFullVersion": "1.0.0"}],
            "scheme": "http",
            "nfServiceStatus": "REGISTERED",
            "ipEndPoints": [{"ipv4Address": "127.0.0.5", "port": 7777}],
            "allowedNfTypes": ["SCP", "SMF"],
            "priority": 0,
            "capacity": 100,
            "load": 0
        }]
    }));
}

#[test]
fn an_nrf_subscription_names_the_nf_type_it_wants_to_hear_about() {
    let _: sbi_base::nnrf_nf_management::types::SubscriptionData = roundtrip(json!({
        "nfStatusNotificationUri": "http://127.0.0.5:7777/nnrf-nfm/v1/nf-status-notify",
        "reqNfType": "AMF",
        "subscrCond": {"nfType": "SMF"},
        "validityTime": "2026-12-01T00:00:00Z"
    }));
    // the other conditions of the union
    let _: sbi_base::nnrf_nf_management::types::SubscrCond =
        roundtrip(json!({"serviceName": "nsmf-pdusession"}));
    let _: sbi_base::nnrf_nf_management::types::SubscrCond =
        roundtrip(json!({"nfInstanceId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001"}));
}

#[test]
fn an_nrf_notification_carries_the_profile() {
    let _: sbi_base::nnrf_nf_management::types::NotificationData = roundtrip(json!({
        "event": "NF_REGISTERED",
        "nfInstanceUri": "http://127.0.0.10:7777/nnrf-nfm/v1/nf-instances/a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
        "nfProfile": {
            "nfInstanceId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
            "nfType": "SMF",
            "nfStatus": "REGISTERED"
        }
    }));
}

#[test]
fn the_udm_answers_with_a_5g_aka_vector() {
    use sbi_base::nudm_ueau::types::{AuthenticationInfoResult, AuthenticationVector};
    let r: AuthenticationInfoResult = roundtrip(json!({
        "authType": "5G_AKA",
        "authenticationVector": {
            "avType": "5G_HE_AKA",
            "rand": "0123456789abcdef0123456789abcdef",
            "xresStar": "0123456789abcdef0123456789abcdef",
            "autn": "0123456789abcdef0123456789abcdef",
            "kausf": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
        },
        "supi": "imsi-999700000000001"
    }));
    assert!(matches!(
        r.authentication_vector,
        Some(AuthenticationVector::Av5GHeAka(_))
    ));
    let r: AuthenticationInfoResult = roundtrip(json!({
        "authType": "EAP_AKA_PRIME",
        "authenticationVector": {
            "avType": "EAP_AKA_PRIME",
            "rand": "0123456789abcdef0123456789abcdef",
            "xres": "0123456789abcdef",
            "autn": "0123456789abcdef0123456789abcdef",
            "ckPrime": "0123456789abcdef0123456789abcdef",
            "ikPrime": "0123456789abcdef0123456789abcdef"
        },
        "supi": "imsi-999700000000001"
    }));
    assert!(matches!(
        r.authentication_vector,
        Some(AuthenticationVector::AvEapAkaPrime(_))
    ));
}

#[test]
fn an_amf_creates_an_sm_context() {
    let _: sbi_base::nsmf_pdu_session::types::SmContextCreateData = roundtrip(json!({
        "supi": "imsi-999700000000001",
        "pei": "imeisv-4370816125816151",
        "pduSessionId": 1,
        "dnn": "internet",
        "sNssai": {"sst": 1},
        "servingNfId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
        "guami": {"plmnId": {"mcc": "999", "mnc": "70"}, "amfId": "020040"},
        "servingNetwork": {"mcc": "999", "mnc": "70"},
        "n1SmMsg": {"contentId": "5gnas-sm"},
        "anType": "3GPP_ACCESS",
        "ratType": "NR",
        "ueLocation": {"nrLocation": {
            "tai": {"plmnId": {"mcc": "999", "mnc": "70"}, "tac": "000001"},
            "ncgi": {"plmnId": {"mcc": "999", "mnc": "70"}, "nrCellId": "000000010"},
            "ueLocationTimestamp": "2026-11-29T01:00:00Z"
        }},
        "ueTimeZone": "+08:00",
        "smContextStatusUri": "http://127.0.0.5:7777/namf-callback/v1/smf-status/imsi-999700000000001/1"
    }));
}

#[test]
fn the_udm_returns_access_and_mobility_subscription_data() {
    let _: sbi_base::nudm_sdm::types::AccessAndMobilitySubscriptionData = roundtrip(json!({
        "gpsis": ["msisdn-886912345678"],
        "subscribedUeAmbr": {"uplink": "1000000 Kbps", "downlink": "2000000 Kbps"},
        "nssai": {
            "defaultSingleNssais": [{"sst": 1}],
            "singleNssais": [{"sst": 1, "sd": "010203"}]
        },
        "ratRestrictions": ["NR"],
        "ueUsageType": 1
    }));
}

#[test]
fn a_problem_with_invalid_params_and_a_cause() {
    let p: sbi_base::ts29571_common_data::types::ProblemDetails = roundtrip(json!({
        "type": "https://example.org/problems/mandatory-ie-missing",
        "title": "Bad request",
        "status": 400,
        "detail": "dnn is missing",
        "cause": "MANDATORY_IE_MISSING",
        "invalidParams": [{"param": "dnn", "reason": "missing"}]
    }));
    assert_eq!(p.status, Some(400));
}

#[test]
fn unknown_properties_are_ignored_and_unknown_enum_values_survive() {
    use sbi_base::nnrf_nf_management::types::{NFProfile, NFType};
    // a newer release adds a property and an NF type: neither may fail the registration
    let wire = json!({
        "nfInstanceId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
        "nfType": "NF_FROM_A_FUTURE_RELEASE",
        "nfStatus": "REGISTERED",
        "aPropertyOfAFutureRelease": {"x": 1}
    });
    let p: NFProfile = serde_json::from_value(wire).unwrap();
    let back = serde_json::to_value(&p).unwrap();
    assert_eq!(back["nfType"], "NF_FROM_A_FUTURE_RELEASE");
    assert!(back.get("aPropertyOfAFutureRelease").is_none());
    let _: NFType = serde_json::from_value(json!("NF_FROM_A_FUTURE_RELEASE")).unwrap();
}

#[test]
fn selection_conditions_of_a_canary_release_keep_their_and_or_groups() {
    use sbi_base::nnrf_nf_management::types::{NFProfile, SelectionConditions};
    // a ConditionGroup carries only `and` / `or`; the all-optional ConditionItem would accept (and empty) it
    let group: SelectionConditions = roundtrip(json!({
        "and": [
            {"consumerNfTypes": ["AMF"]},
            {"or": [{"supiRangeList": [{"start": "100", "end": "199"}]}, {"consumerNfTypes": ["SMF"]}]}
        ]
    }));
    assert!(
        matches!(group, SelectionConditions::ConditionGroup(_)),
        "{group:?}"
    );
    let item: SelectionConditions = roundtrip(json!({"consumerNfTypes": ["AMF"]}));
    assert!(
        matches!(item, SelectionConditions::ConditionItem(_)),
        "{item:?}"
    );
    // inside a profile
    let _: NFProfile = roundtrip(json!({
        "nfInstanceId": "a9f2c1a2-5b6e-41ee-9a53-a7f8c9d3e001",
        "nfType": "AMF",
        "nfStatus": "CANARY_RELEASE",
        "selectionConditions": {"or": [{"consumerNfTypes": ["SMF"]}, {"consumerNfTypes": ["AUSF"]}]}
    }));
}

#[test]
fn the_root_of_the_generic_nrm_keeps_the_branch_it_carries() {
    use sbi_base::generic_nrm::types::NrmRoot;
    let _: NrmRoot = roundtrip(json!({"ManagedElement": []}));
    let _: NrmRoot = roundtrip(json!({"SubNetwork": []}));
}

#[test]
fn an_array_is_not_read_as_the_all_optional_struct_next_to_it() {
    use sbi_base::nudm_sdm::types::ImmediateReport;
    // serde reads a JSON array into a struct field by field: `SubscriptionDataSets` (all optional) would take
    // `[]` and answer `{}`
    let r: ImmediateReport = roundtrip(json!([]));
    assert!(matches!(r, ImmediateReport::SharedDataList(_)), "{r:?}");
    let r: ImmediateReport = roundtrip(json!({}));
    assert!(
        matches!(r, ImmediateReport::SubscriptionDataSets(_)),
        "{r:?}"
    );
}

#[test]
fn an_integer_threshold_stays_an_integer() {
    use sbi_base::ts26532_common_data::types::DataReportingCondition;
    // `anyOf` of Double, Float, Int32, ...: the float member first would turn 100 into 100.0, which a strict
    // peer rejects for an integer
    for threshold in [json!(100), json!(-7), json!(3_000_000_000_i64), json!(1.5)] {
        let _: DataReportingCondition = roundtrip(json!({
            "contextIds": ["c1"],
            "type": "THRESHOLD",
            "threshold": threshold
        }));
    }
}

#[test]
fn a_removable_extensible_enum_keeps_null_known_and_unknown_values() {
    use sbi_base::npcf_sm_policy_control::types::{ChargingData, PccRule};
    // TS 29.512 `afSigProtocol`, `meteringMethod`, `reportingLevel`: anyOf [enum, NullValue, string]. A `null`
    // removes the attribute and must not come back as an absent one.
    let _: PccRule = roundtrip(json!({"pccRuleId": "r1", "afSigProtocol": null}));
    let _: PccRule = roundtrip(json!({"pccRuleId": "r1", "afSigProtocol": "SIP"}));
    let _: PccRule = roundtrip(json!({"pccRuleId": "r1", "afSigProtocol": "A_FUTURE_PROTOCOL"}));
    let _: PccRule = roundtrip(json!({"pccRuleId": "r1"}));
    let _: ChargingData = roundtrip(json!({
        "chgId": "c1", "meteringMethod": null, "reportingLevel": null
    }));
}
