//! `ExtEnum<E>`: the 3GPP *extensible enum* pattern.
//!
//! The specs model forward-compatible enumerations as `anyOf: [ {type: string, enum: [...]}, {type: string} ]`:
//! a receiver must accept values defined in a later release. `ExtEnum` tries the known enum first and
//! falls back to the raw string, so unknown values never fail deserialisation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExtEnum<E> {
    Known(E),
    /// A value not (yet) defined by the generated enum.
    Other(String),
}

impl<E> ExtEnum<E> {
    pub fn known(&self) -> Option<&E> {
        match self {
            ExtEnum::Known(e) => Some(e),
            ExtEnum::Other(_) => None,
        }
    }
    pub fn other(&self) -> Option<&str> {
        match self {
            ExtEnum::Known(_) => None,
            ExtEnum::Other(s) => Some(s),
        }
    }
    pub fn is_known(&self) -> bool {
        matches!(self, ExtEnum::Known(_))
    }
}

impl<E> From<E> for ExtEnum<E> {
    fn from(e: E) -> Self {
        ExtEnum::Known(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum Access {
        #[serde(rename = "3GPP_ACCESS")]
        ThreeGpp,
        #[serde(rename = "NON_3GPP_ACCESS")]
        Non3Gpp,
    }

    #[test]
    fn known_and_unknown_values() {
        let k: ExtEnum<Access> = serde_json::from_str(r#""3GPP_ACCESS""#).unwrap();
        assert_eq!(k.known(), Some(&Access::ThreeGpp));
        let u: ExtEnum<Access> = serde_json::from_str(r#""FUTURE_ACCESS""#).unwrap();
        assert_eq!(u.other(), Some("FUTURE_ACCESS"));
        assert!(!u.is_known());
        assert_eq!(serde_json::to_string(&u).unwrap(), r#""FUTURE_ACCESS""#);
        assert_eq!(
            serde_json::to_string(&ExtEnum::from(Access::Non3Gpp)).unwrap(),
            r#""NON_3GPP_ACCESS""#
        );
    }
}
