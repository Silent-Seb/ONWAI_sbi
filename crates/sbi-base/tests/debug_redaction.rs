//! Messages that carry a bearer token or key material must not print it through `{:?}` (it would end up in
//! logs). The generated structs with such properties have a hand-written `Debug`.
//!
//! slice-roots: nnrf_access_token::AccessTokenRsp, nudm_ueau::Av5GHeAka, subscription_data::AuthenticationSubscription
//! slice-roots: namf_communication::KeyAmf, ts29571_common_data::MbsKeyInfo, nudm_ueau::AvEapAkaPrime

use sbi_base::nnrf_access_token::types::AccessTokenRsp;
use sbi_base::nudm_ueau::types::Av5GHeAka;
use sbi_base::subscription_data::types::AuthenticationSubscription;
use serde_json::json;

#[test]
fn a_required_secret_is_redacted_and_the_rest_is_printed() {
    let rsp: AccessTokenRsp = serde_json::from_value(
        json!({"access_token": "eyJ-SECRET-JWT", "token_type": "Bearer", "expires_in": 3600}),
    )
    .unwrap();
    let text = format!("{rsp:?}");
    assert!(!text.contains("SECRET"), "{text}");
    assert!(
        text.contains("<redacted>") && text.contains("3600") && text.contains("Bearer"),
        "{text}"
    );
    // the value itself is untouched
    assert_eq!(rsp.access_token, "eyJ-SECRET-JWT");
    assert_eq!(
        serde_json::to_value(&rsp).unwrap()["access_token"],
        "eyJ-SECRET-JWT"
    );
}

#[test]
fn key_material_of_an_authentication_vector_is_redacted() {
    let av: Av5GHeAka = serde_json::from_value(json!({
        "avType": "5G_HE_AKA",
        "rand": "0123456789abcdef0123456789abcdef",
        "xresStar": "00112233445566778899aabbccddeeff",
        "autn": "0123456789abcdef0123456789abcdef",
        "kausf": "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100",
    }))
    .unwrap();
    let text = format!("{av:?}");
    assert!(
        !text.contains("ffeeddcc") && !text.contains("00112233"),
        "{text}"
    );
    // not secret: printed
    assert!(text.contains("0123456789abcdef"), "{text}");
}

#[test]
fn an_optional_secret_keeps_its_shape() {
    let with: AuthenticationSubscription = serde_json::from_value(json!({
        "authenticationMethod": "5G_AKA",
        "encPermanentKey": "AABBCCDD-PERMANENT"
    }))
    .unwrap();
    let text = format!("{with:?}");
    assert!(!text.contains("PERMANENT"), "{text}");
    assert!(text.contains("Some(<redacted>)"), "{text}");
    let without: AuthenticationSubscription =
        serde_json::from_value(json!({"authenticationMethod": "5G_AKA"})).unwrap();
    let text = format!("{without:?}");
    assert!(text.contains("enc_permanent_key: None"), "{text}");
}

#[test]
fn k_amf_mbs_keys_and_the_eap_msk_are_redacted() {
    let k: sbi_base::namf_communication::types::KeyAmf =
        serde_json::from_value(json!({"keyType": "KAMF", "keyVal": "KAMF-SECRET-VALUE"})).unwrap();
    let text = format!("{k:?}");
    assert!(!text.contains("SECRET") && text.contains("Kamf"), "{text}");

    let m: sbi_base::ts29571_common_data::types::MbsKeyInfo = serde_json::from_value(json!({
        "keyDomainId": "AAAA", "mskId": "MSKIDSECRET", "msk": "MSKSECRET", "mtkId": "MTKIDVALUE", "mtk": "MTKSECRET"
    }))
    .unwrap();
    let text = format!("{m:?}");
    assert!(
        !text.contains("MSKSECRET") && !text.contains("MTKSECRET"),
        "{text}"
    );

    let av: sbi_base::nudm_ueau::types::AvEapAkaPrime = serde_json::from_value(json!({
        "avType": "EAP_AKA_PRIME",
        "rand": "0123456789abcdef0123456789abcdef",
        "xres": "XRESSECRET0123",
        "autn": "0123456789abcdef0123456789abcdef",
        "ckPrime": "0123456789abcdef0123456789abcdef",
        "ikPrime": "0123456789abcdef0123456789abcdef"
    }))
    .unwrap();
    assert!(!format!("{av:?}").contains("XRESSECRET"));
}
