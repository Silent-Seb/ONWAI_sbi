//! Support for generated unions whose members cannot be told apart by their required properties.
//!
//! An untagged enum tries its members in order, so a member whose properties are all optional (3GPP
//! `ConditionItem`, the TS 28 NRM wrappers) accepts every object and hides the members after it: a
//! `ConditionGroup {"and": [...]}` would come back as an empty `ConditionItem`. The specs keep such members
//! apart with `not: required: [...]`, which serde cannot express. Generated code asks [`by_overlap`] for the
//! order instead: the member that declares most of the instance's keys first, ties in spec order.

use serde_json::Value;

/// Indices into `members` (the property names each member declares), best match first.
///
/// For an object the score of a member is the number of the object's keys it declares; every other kind of
/// value keeps the spec order.
pub fn by_overlap(value: &Value, members: &[&[&str]]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..members.len()).collect();
    if let Value::Object(map) = value {
        let score = |i: usize| members[i].iter().filter(|p| map.contains_key(**p)).count();
        // stable: equal scores keep the spec order
        order.sort_by_key(|&i| std::cmp::Reverse(score(i)));
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_member_that_declares_the_keys_comes_first() {
        let members: &[&[&str]] = &[&["consumerNfTypes", "supiRangeList"], &["and", "or"]];
        assert_eq!(by_overlap(&json!({"and": []}), members), [1, 0]);
        assert_eq!(by_overlap(&json!({"supiRangeList": []}), members), [0, 1]);
        // no key matches, or a tie: the spec order
        assert_eq!(by_overlap(&json!({}), members), [0, 1]);
        assert_eq!(by_overlap(&json!({"x": 1}), members), [0, 1]);
        assert_eq!(by_overlap(&json!("text"), members), [0, 1]);
        // an unknown key does not move the choice
        assert_eq!(by_overlap(&json!({"future": 1, "or": []}), members), [1, 0]);
    }
}
