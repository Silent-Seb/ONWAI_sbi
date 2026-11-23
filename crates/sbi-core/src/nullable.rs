//! `Nullable<T>`: the 3GPP "removable attribute" (`…Rm`) pattern.
//!
//! In the OpenAPI files an `XxxRm` schema is `anyOf: [Xxx, NullValue]`: the attribute may be
//! absent (leave unchanged), `null` (remove it) or a value. Generated structs represent the field as
//! `Option<Nullable<T>>`: `None` = absent, `Some(Null)` = explicit `null`, `Some(Value(v))` = value.
//!
//! ```text
//! #[serde(default, skip_serializing_if = "Option::is_none", with = "sbi_core::nullable::field")]
//! pub dnn: Option<Nullable<Dnn>>,
//! ```

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nullable<T> {
    /// Explicit JSON `null`.
    Null,
    Value(T),
}

impl<T> Nullable<T> {
    pub fn is_null(&self) -> bool {
        matches!(self, Nullable::Null)
    }
    pub fn as_ref(&self) -> Nullable<&T> {
        match self {
            Nullable::Null => Nullable::Null,
            Nullable::Value(v) => Nullable::Value(v),
        }
    }
    pub fn into_option(self) -> Option<T> {
        match self {
            Nullable::Null => None,
            Nullable::Value(v) => Some(v),
        }
    }
}

impl<T> From<T> for Nullable<T> {
    fn from(v: T) -> Self {
        Nullable::Value(v)
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Nullable::Null => s.serialize_none(),
            Nullable::Value(v) => v.serialize(s),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(d)? {
            None => Nullable::Null,
            Some(v) => Nullable::Value(v),
        })
    }
}

/// `#[serde(with = ...)]` adapter for `Option<Nullable<T>>` fields. Combine with
/// `#[serde(default, skip_serializing_if = "Option::is_none")]` so that an absent field stays `None`
/// while a present `null` becomes `Some(Nullable::Null)` (plain `Option` would collapse both).
pub mod field {
    use super::Nullable;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<T: Serialize, S: Serializer>(
        v: &Option<Nullable<T>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match v {
            None => s.serialize_none(),
            Some(n) => n.serialize(s),
        }
    }

    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Nullable<T>>, D::Error> {
        Nullable::<T>::deserialize(d).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Doc {
        #[serde(default, skip_serializing_if = "Option::is_none", with = "field")]
        dnn: Option<Nullable<String>>,
    }

    #[test]
    fn absent_null_and_value_are_distinct() {
        let absent: Doc = serde_json::from_str("{}").unwrap();
        let null: Doc = serde_json::from_str(r#"{"dnn":null}"#).unwrap();
        let value: Doc = serde_json::from_str(r#"{"dnn":"internet"}"#).unwrap();
        assert_eq!(absent.dnn, None);
        assert_eq!(null.dnn, Some(Nullable::Null));
        assert_eq!(value.dnn, Some(Nullable::Value("internet".into())));
    }

    #[test]
    fn serialises_back_identically() {
        for json in ["{}", r#"{"dnn":null}"#, r#"{"dnn":"internet"}"#] {
            let d: Doc = serde_json::from_str(json).unwrap();
            assert_eq!(serde_json::to_string(&d).unwrap(), json);
        }
    }

    #[test]
    fn helpers() {
        assert!(Nullable::<u8>::Null.is_null());
        assert_eq!(Nullable::from(3).into_option(), Some(3));
        assert_eq!(Nullable::Value(3).as_ref(), Nullable::Value(&3));
    }
}
