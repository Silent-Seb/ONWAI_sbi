//! Instances built from the 3GPP OpenAPI schemas themselves round-trip through the generated types.
//!
//! The 3GPP YAML files hold almost no example JSON, so this test synthesises one from the schema: every
//! property (not only the required ones), enums take their first value, `oneOf`/`anyOf` their first
//! non-null branch, `allOf` is merged, arrays get one item, maps one entry. The instance must deserialise
//! into the generated Rust type and serialise back to exactly the same JSON. That checks the generator's
//! reading of the real schemas (renames, flatten, unions, nullable, boxing) without hand-written payloads.
//!
//! Needs the spec checkout: `$SBI_SPECS`, else `specs/5G_APIs` of the enclosing workspace. Without it the
//! test is skipped, except when the `CI` environment variable is set.
//!
//! slice-roots: ts29571_common_data::Snssai, ts29571_common_data::PlmnId, ts29571_common_data::Tai
//! slice-roots: ts29571_common_data::Ambr, ts29571_common_data::ProblemDetails
//! slice-roots: nnrf_nf_management::NFProfile, nsmf_pdu_session::SmContextCreateData
//! slice-roots: namf_communication::UeContextCreateData, nudm_sdm::AccessAndMobilitySubscriptionData
//! slice-roots: npcf_sm_policy_control::SmPolicyDecision
//! slice-roots: event_exposure::QoEMetricsCollection, namf_location::ProblemDetailsProvidePosInfo
//! slice-roots: nnrf_nf_management::NotificationData

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};

type Docs = BTreeMap<String, Value>;

/// The spec checkout, or `None` (skip) when there is none.
fn spec_dir() -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let from_env = std::env::var_os("SBI_SPECS").map(PathBuf::from);
    let from_workspace = manifest.ancestors().map(|a| a.join("specs/5G_APIs"));
    for dir in from_env.into_iter().chain(from_workspace) {
        if dir.join("TS29571_CommonData.yaml").exists() {
            return Some(dir);
        }
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "CI is set but there is no spec checkout (git submodule update --init specs/5G_APIs)"
    );
    eprintln!("skipped: no spec checkout");
    None
}

struct Synth {
    dir: PathBuf,
    docs: Docs,
    /// Which non-null branch of every `oneOf`/`anyOf` to build (`SYNTH_BRANCH`, default the first); a branch
    /// past the last one builds the last. Untagged unions are tried in order, so a member that an earlier
    /// member also accepts is only caught by building *that* member.
    branch: usize,
    /// `SYNTH_ENUM=n`: use the n-th value of every enumeration (default the first; past the last: the last).
    enum_pick: usize,
    /// `SYNTH_MIN=1`: only the required properties of every object.
    minimal: bool,
    /// `SYNTH_NULL=1`: a removable attribute (`anyOf` with `NullValue`) is `null`, as in a merge patch that removes it.
    null: bool,
}

impl Synth {
    /// The variation of the instances comes from `SYNTH_BRANCH`, `SYNTH_ENUM` and `SYNTH_MIN`.
    fn from_env(dir: PathBuf) -> Self {
        let num = |name: &str| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0)
        };
        Synth {
            dir,
            docs: Docs::new(),
            branch: num("SYNTH_BRANCH"),
            enum_pick: num("SYNTH_ENUM"),
            minimal: num("SYNTH_MIN") != 0,
            null: num("SYNTH_NULL") != 0,
        }
    }

    fn doc(&mut self, file: &str) -> &Value {
        let dir = self.dir.clone();
        self.docs.entry(file.to_string()).or_insert_with(|| {
            let text =
                std::fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            // YAML -> JSON value (the specs are JSON-compatible YAML data)
            let v: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
            serde_json::to_value(v).unwrap()
        })
    }

    /// Resolves `ref` (relative to `file`) to `(file, schema)`.
    fn resolve(&mut self, file: &str, r: &str) -> (String, Value) {
        let (f, ptr) = r.split_once('#').unwrap_or((r, ""));
        let target = if f.is_empty() {
            file.to_string()
        } else {
            f.to_string()
        };
        let ptr = decode(ptr);
        let doc = self.doc(&target);
        let v = doc
            .pointer(&ptr)
            .unwrap_or_else(|| panic!("unresolved $ref {r} in {file}"))
            .clone();
        (target, v)
    }

    /// An instance of the schema `s` (found in `file`); `seen` holds the `$ref`s being expanded.
    fn make(&mut self, file: &str, s: &Value, seen: &mut Vec<String>, depth: usize) -> Value {
        if let Some(r) = s.get("$ref").and_then(Value::as_str) {
            let key = format!("{file}|{r}");
            let (f, target) = self.resolve(file, r);
            seen.push(key);
            let v = self.make(&f, &target, seen, depth);
            seen.pop();
            return v;
        }
        if let Some(parts) = s.get("allOf").and_then(Value::as_array) {
            let mut merged = Map::new();
            let mut other = None;
            for p in parts {
                match self.make(file, p, seen, depth) {
                    Value::Object(o) => merged.extend(o),
                    v => other = Some(v),
                }
            }
            // properties next to allOf; `required` lists inside the members (`allOf: [{required: [a]}, …]`)
            // apply to them too
            if s.get("properties").is_some() {
                let mut sibling = s.clone();
                sibling.as_object_mut().unwrap().remove("allOf");
                let mut required: Vec<Value> = s
                    .get("required")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for p in parts {
                    if let Some(r) = p.get("required").and_then(Value::as_array) {
                        required.extend(r.iter().cloned());
                    }
                }
                sibling["required"] = Value::Array(required);
                if let Value::Object(o) = self.make(file, &sibling, seen, depth) {
                    merged.extend(o);
                }
            }
            return match (merged.is_empty(), other) {
                (true, Some(v)) => v,
                _ => Value::Object(merged),
            };
        }
        for key in ["oneOf", "anyOf"] {
            if let Some(branches) = s.get(key).and_then(Value::as_array) {
                // an object with `properties` and a validation-only anyOf/oneOf is a plain object
                if s.get("properties").is_none() {
                    if self.null && branches.iter().any(is_null_branch) {
                        return Value::Null;
                    }
                    let real: Vec<&Value> =
                        branches.iter().filter(|b| !is_null_branch(b)).collect();
                    let pick = real
                        .get(self.branch)
                        .or(real.last())
                        .copied()
                        .unwrap_or(&branches[0]);
                    return self.make(file, pick, seen, depth);
                }
            }
        }
        if let Some(e) = s.get("enum").and_then(Value::as_array) {
            let real: Vec<&Value> = e.iter().filter(|v| !v.is_null()).collect();
            let first = real
                .get(self.enum_pick)
                .or(real.last())
                .map(|v| (*v).clone())
                .unwrap_or(Value::Null);
            // in a `type: string` enum, unquoted `TRUE` / `1` stand for the strings "TRUE" / "1"
            let is_text = s.get("type").and_then(Value::as_str) == Some("string");
            return match first {
                Value::Bool(b) if is_text => json!(b.to_string().to_uppercase()),
                Value::Number(n) if is_text => json!(n.to_string()),
                v => v,
            };
        }
        let ty = s.get("type").and_then(Value::as_str);
        let is_object = ty == Some("object")
            || (ty.is_none()
                && (s.get("properties").is_some() || s.get("additionalProperties").is_some()));
        if is_object {
            {
                let mut o = Map::new();
                let required: Vec<&str> = s
                    .get("required")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                if let Some(props) = s.get("properties").and_then(Value::as_object) {
                    for (name, ps) in props {
                        let recursive = ref_key(file, ps).is_some_and(|k| seen.contains(&k));
                        if (recursive || depth > 5) && !required.contains(&name.as_str()) {
                            continue;
                        }
                        if self.minimal && !required.contains(&name.as_str()) {
                            continue;
                        }
                        // an optional property that may be null ("remove it")
                        if self.null
                            && ps.get("nullable").and_then(Value::as_bool) == Some(true)
                            && !required.contains(&name.as_str())
                        {
                            o.insert(name.clone(), Value::Null);
                            continue;
                        }
                        if recursive {
                            // a required recursive member cannot be finite; give up on this branch
                            continue;
                        }
                        o.insert(name.clone(), self.make(file, ps, seen, depth + 1));
                    }
                }
                if let Some(ap) = s.get("additionalProperties").filter(|v| v.is_object()) {
                    let ap = ap.clone();
                    if depth <= 5 && !self.minimal {
                        o.insert("k".into(), self.make(file, &ap, seen, depth + 1));
                    }
                }
                return Value::Object(o);
            }
        }
        match ty {
            Some("array") => {
                let n = s
                    .get("minItems")
                    .and_then(Value::as_u64)
                    .unwrap_or(1)
                    .clamp(1, 2) as usize;
                match s.get("items") {
                    Some(items) if depth <= 5 => {
                        let items = items.clone();
                        Value::Array(
                            (0..n)
                                .map(|_| self.make(file, &items, seen, depth + 1))
                                .collect(),
                        )
                    }
                    _ => Value::Array(vec![]),
                }
            }
            Some("integer") => {
                let min = s.get("minimum").and_then(Value::as_i64).unwrap_or(1);
                let max = s.get("maximum").and_then(Value::as_i64).unwrap_or(i64::MAX);
                json!(min.min(max))
            }
            Some("number") => json!(1.5),
            Some("boolean") => json!(true),
            Some("string") => match s.get("format").and_then(Value::as_str) {
                Some("date-time") => json!("2026-01-01T00:00:00Z"),
                Some("date") => json!("2026-01-01"),
                Some("uri") => json!("https://example.org/x"),
                Some("byte" | "binary") => json!("AAAA"),
                _ => json!("x"),
            },
            _ => json!({}),
        }
    }
}

fn ref_key(file: &str, s: &Value) -> Option<String> {
    s.get("$ref")
        .and_then(Value::as_str)
        .map(|r| format!("{file}|{r}"))
}

fn is_null_branch(b: &Value) -> bool {
    b.get("$ref")
        .and_then(Value::as_str)
        .is_some_and(|r| r.ends_with("/NullValue"))
        || b.get("enum")
            .and_then(Value::as_array)
            .is_some_and(|e| e.iter().all(Value::is_null))
}

fn decode(s: &str) -> String {
    let mut out = String::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(n) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(n as char);
            i += 3;
        } else {
            out.push(b[i] as char);
            i += 1;
        }
    }
    out
}

/// Builds an instance of `schema` from `file`, deserialises it into `T` and serialises it back.
fn check_with<T: Serialize + DeserializeOwned>(synth: &mut Synth, file: &str, schema: &str) {
    let root = json!({ "$ref": format!("#/components/schemas/{schema}") });
    let instance = synth.make(file, &root, &mut Vec::new(), 0);
    let typed: T = serde_json::from_value(instance.clone()).unwrap_or_else(|e| {
        panic!("{schema}: cannot deserialise the instance built from the spec: {e}\n{instance:#}")
    });
    let back = serde_json::to_value(&typed).unwrap();
    if back != instance {
        let mut diffs = Vec::new();
        json_diff(&instance, &back, "", &mut diffs);
        panic!(
            "{schema}: the instance does not survive deserialise -> serialise; first differences (instance -> after):\n  {}",
            diffs.into_iter().take(12).collect::<Vec<_>>().join("\n  ")
        );
    }
}

/// Paths where `a` and `b` differ.
fn json_diff(a: &Value, b: &Value, path: &str, out: &mut Vec<String>) {
    let show = |v: &Value| {
        let t = v.to_string();
        if t.len() > 80 {
            format!("{}…", &t[..80])
        } else {
            t
        }
    };
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, v) in x {
                match y.get(k) {
                    Some(w) => json_diff(v, w, &format!("{path}/{k}"), out),
                    None => out.push(format!("{path}/{k}: {} -> (dropped)", show(v))),
                }
            }
            for (k, w) in y {
                if !x.contains_key(k) {
                    out.push(format!("{path}/{k}: (absent) -> {}", show(w)));
                }
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                json_diff(v, w, &format!("{path}[{i}]"), out);
            }
        }
        _ if a != b => out.push(format!("{path}: {} -> {}", show(a), show(b))),
        _ => {}
    }
}

fn check<T: Serialize + DeserializeOwned>(file: &str, schema: &str) {
    let Some(dir) = spec_dir() else { return };
    let mut synth = Synth::from_env(dir);
    check_with::<T>(&mut synth, file, schema);
}

#[test]
fn snssai() {
    check::<sbi_base::ts29571_common_data::types::Snssai>("TS29571_CommonData.yaml", "Snssai");
}

#[test]
fn plmn_id() {
    check::<sbi_base::ts29571_common_data::types::PlmnId>("TS29571_CommonData.yaml", "PlmnId");
}

#[test]
fn tai() {
    check::<sbi_base::ts29571_common_data::types::Tai>("TS29571_CommonData.yaml", "Tai");
}

#[test]
fn ambr() {
    check::<sbi_base::ts29571_common_data::types::Ambr>("TS29571_CommonData.yaml", "Ambr");
}

#[test]
fn problem_details() {
    check::<sbi_base::ts29571_common_data::types::ProblemDetails>(
        "TS29571_CommonData.yaml",
        "ProblemDetails",
    );
}

#[test]
fn nf_profile() {
    check::<sbi_base::nnrf_nf_management::types::NFProfile>(
        "TS29510_Nnrf_NFManagement.yaml",
        "NFProfile",
    );
}

#[test]
fn sm_context_create_data() {
    check::<sbi_base::nsmf_pdu_session::types::SmContextCreateData>(
        "TS29502_Nsmf_PDUSession.yaml",
        "SmContextCreateData",
    );
}

#[test]
fn ue_context_create_data() {
    check::<sbi_base::namf_communication::types::UeContextCreateData>(
        "TS29518_Namf_Communication.yaml",
        "UeContextCreateData",
    );
}

#[test]
fn access_and_mobility_subscription_data() {
    check::<sbi_base::nudm_sdm::types::AccessAndMobilitySubscriptionData>(
        "TS29503_Nudm_SDM.yaml",
        "AccessAndMobilitySubscriptionData",
    );
}

#[test]
fn sm_policy_decision() {
    check::<sbi_base::npcf_sm_policy_control::types::SmPolicyDecision>(
        "TS29512_Npcf_SMPolicyControl.yaml",
        "SmPolicyDecision",
    );
}

// `allOf` members that declare the same property as a sibling are merged, not flattened (a flattened base
// would lose the key to the sibling field and then miss its required member, or write it twice)

#[test]
fn qoe_metrics_collection() {
    check::<sbi_base::event_exposure::types::QoEMetricsCollection>(
        "TS26512_EventExposure.yaml",
        "QoEMetricsCollection",
    );
}

#[test]
fn problem_details_provide_pos_info() {
    check::<sbi_base::namf_location::types::ProblemDetailsProvidePosInfo>(
        "TS29518_Namf_Location.yaml",
        "ProblemDetailsProvidePosInfo",
    );
}

#[test]
fn notification_data() {
    check::<sbi_base::nnrf_nf_management::types::NotificationData>(
        "TS29510_Nnrf_NFManagement.yaml",
        "NotificationData",
    );
}
