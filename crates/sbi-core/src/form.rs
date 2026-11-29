//! `application/x-www-form-urlencoded` bodies (the NRF access token request of TS 29.510 and the CAPIF
//! token request of TS 29.222 are sent this way).
//!
//! A form is a flat list of `name=value` pairs, so a schema's properties are mapped one by one. How a
//! property is written depends on its schema, which the generated code passes as a [`Field`] list:
//! a scalar is its text, an array is repeated pairs (OpenAPI `style: form`, `explode: true`, the default),
//! and a property whose `encoding` says `contentType: application/json` (or an object, which the
//! specs never leave to the default) is JSON text.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::error::{Error, Result};
use crate::serve::QueryParams;
use crate::uri::encode_component;

/// How one property of a form schema is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// text (also enumerations and extensible enumerations)
    Text,
    Int,
    Num,
    Bool,
    /// JSON text (`encoding: { <name>: { contentType: application/json } }`, objects)
    Json,
    /// repeated pairs of text, integers, numbers or booleans
    TextList,
    IntList,
    NumList,
    BoolList,
}

/// A property of the form's schema: its name on the wire and how it is written.
pub type Field = (&'static str, Kind);

impl Kind {
    fn is_list(self) -> bool {
        matches!(
            self,
            Kind::TextList | Kind::IntList | Kind::NumList | Kind::BoolList
        )
    }
}

fn kind_of(fields: &[Field], name: &str) -> Option<Kind> {
    fields.iter().find(|(n, _)| *n == name).map(|(_, k)| *k)
}

/// One scalar as text. Anything that is not a scalar is JSON text.
fn scalar_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

/// Renders `value` (a struct that serialises to a JSON object) as the body of a form.
pub fn encode<T: Serialize + ?Sized>(value: &T, fields: &[Field]) -> Result<String> {
    let Value::Object(map) = serde_json::to_value(value).map_err(Error::Encode)? else {
        return Err(Error::Form("a form body must be an object".into()));
    };
    let mut pairs: Vec<String> = Vec::new();
    let mut push = |name: &str, text: &str| {
        pairs.push(format!(
            "{}={}",
            encode_component(name),
            encode_component(text)
        ));
    };
    for (name, v) in &map {
        match (v, kind_of(fields, name)) {
            (Value::Null, _) => {}
            (Value::Array(items), Some(k)) if k.is_list() => {
                for item in items {
                    push(name, &scalar_text(item));
                }
            }
            (_, Some(Kind::Json)) | (Value::Object(_) | Value::Array(_), _) => {
                push(name, &v.to_string());
            }
            _ => push(name, &scalar_text(v)),
        }
    }
    Ok(pairs.join("&"))
}

fn scalar_from(kind: Kind, text: &str) -> std::result::Result<Value, String> {
    Ok(match kind {
        Kind::Int | Kind::IntList => match (text.parse::<i64>(), text.parse::<u64>()) {
            (Ok(i), _) => Value::from(i),
            (_, Ok(u)) => Value::from(u),
            _ => return Err(format!("`{text}` is not an integer")),
        },
        Kind::Num | Kind::NumList => serde_json::Number::from_f64(
            text.parse::<f64>()
                .map_err(|_| format!("`{text}` is not a number"))?,
        )
        .map(Value::Number)
        .ok_or_else(|| format!("`{text}` is not a finite number"))?,
        Kind::Bool | Kind::BoolList => match text {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => return Err(format!("`{text}` is not true or false")),
        },
        Kind::Text | Kind::TextList => Value::String(text.to_string()),
        Kind::Json => serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?,
    })
}

/// Reads the body of a form into `T`. Names the schema does not describe are read as text; an integer, number
/// or boolean that does not parse is an error naming the property.
pub fn decode<T: DeserializeOwned>(
    body: &[u8],
    fields: &[Field],
) -> std::result::Result<T, String> {
    let text = std::str::from_utf8(body).map_err(|_| "the form is not valid UTF-8".to_string())?;
    let query = QueryParams::parse(Some(text));
    let mut map = Map::new();
    for (name, raw) in query.pairs() {
        let kind = kind_of(fields, name).unwrap_or(Kind::Text);
        let v = scalar_from(kind, raw).map_err(|e| format!("form field `{name}`: {e}"))?;
        if kind.is_list() {
            if let Value::Array(a) = map
                .entry(name.clone())
                .or_insert_with(|| Value::Array(Vec::new()))
            {
                a.push(v);
            }
        } else {
            // a repeated scalar keeps the first value, like query parameters
            map.entry(name.clone()).or_insert(v);
        }
    }
    serde_json::from_value(Value::Object(map)).map_err(|e| format!("invalid form: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Req {
        grant_type: String,
        scope: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flag: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plmn: Option<Plmn>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        nsi: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ids: Option<Vec<i64>>,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Plmn {
        mcc: String,
        mnc: String,
    }

    const FIELDS: &[Field] = &[
        ("grant_type", Kind::Text),
        ("scope", Kind::Text),
        ("count", Kind::Int),
        ("flag", Kind::Bool),
        ("plmn", Kind::Json),
        ("nsi", Kind::TextList),
        ("ids", Kind::IntList),
    ];

    fn sample() -> Req {
        Req {
            grant_type: "client_credentials".into(),
            scope: "nnrf-nfm nnrf-disc".into(),
            count: Some(7),
            flag: Some(true),
            plmn: Some(Plmn {
                mcc: "001".into(),
                mnc: "01".into(),
            }),
            nsi: Some(vec!["a b".into(), "c&d".into()]),
            ids: Some(vec![1, 2]),
        }
    }

    #[test]
    fn a_form_is_scalars_repeated_lists_and_json_text() {
        let body = encode(&sample(), FIELDS).unwrap();
        let pairs: Vec<&str> = body.split('&').collect();
        assert!(pairs.contains(&"grant_type=client_credentials"));
        // a space is `%20` (every form reader accepts it), a `&` inside a value is escaped
        assert!(pairs.contains(&"scope=nnrf-nfm%20nnrf-disc"));
        assert!(pairs.contains(&"count=7"));
        assert!(pairs.contains(&"flag=true"));
        assert!(pairs.contains(&"nsi=a%20b"));
        assert!(pairs.contains(&"nsi=c%26d"));
        assert!(pairs.contains(&"ids=1") && pairs.contains(&"ids=2"));
        let json = pairs.iter().find(|p| p.starts_with("plmn=")).unwrap();
        assert_eq!(
            percent_encoding::percent_decode_str(&json[5..])
                .decode_utf8()
                .unwrap(),
            r#"{"mcc":"001","mnc":"01"}"#
        );
    }

    #[test]
    fn what_is_encoded_decodes_to_the_same_value() {
        let body = encode(&sample(), FIELDS).unwrap();
        assert_eq!(decode::<Req>(body.as_bytes(), FIELDS).unwrap(), sample());
    }

    #[test]
    fn a_single_item_list_is_still_a_list() {
        let r: Req = decode(b"grant_type=g&scope=s&nsi=only&ids=5", FIELDS).unwrap();
        assert_eq!(r.nsi, Some(vec!["only".to_string()]));
        assert_eq!(r.ids, Some(vec![5]));
    }

    #[test]
    fn other_stacks_write_a_space_as_plus() {
        let r: Req = decode(b"grant_type=client_credentials&scope=a+b", FIELDS).unwrap();
        assert_eq!(r.scope, "a b");
    }

    #[test]
    fn a_number_that_is_not_one_names_the_field() {
        let e = decode::<Req>(b"grant_type=g&scope=s&count=x", FIELDS).unwrap_err();
        assert!(e.contains("count"), "{e}");
        let e = decode::<Req>(b"grant_type=g&scope=s&flag=maybe", FIELDS).unwrap_err();
        assert!(e.contains("flag"), "{e}");
    }

    #[test]
    fn a_missing_required_field_is_an_error() {
        assert!(decode::<Req>(b"scope=s", FIELDS).is_err());
    }
}
