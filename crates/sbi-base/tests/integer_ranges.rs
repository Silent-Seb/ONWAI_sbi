//! Integer schemas whose declared range is wider than their Rust type would suggest.
//!
//! slice-roots: ts29571_common_data::Uint32, ts29571_common_data::Uint32Rm
//! slice-roots: ts29571_common_data::Uint64, ts29571_common_data::Uint64Rm

use sbi_base::ts29571_common_data::types::{Uint32, Uint32Rm, Uint64, Uint64Rm};
use sbi_core::Nullable;

#[test]
fn uint64_holds_the_full_unsigned_range() {
    let max: Uint64 = serde_json::from_str("18446744073709551615").unwrap();
    assert_eq!(max, u64::MAX);
    assert_eq!(serde_json::to_string(&max).unwrap(), "18446744073709551615");
    let rm: Uint64Rm = serde_json::from_str("18446744073709551615").unwrap();
    assert_eq!(rm, Nullable::Value(u64::MAX));
}

#[test]
fn uint32_rm_holds_the_full_unsigned_32_bit_range() {
    // the schema says `format: int32` but `maximum: 4294967295`
    let rm: Uint32Rm = serde_json::from_str("4294967295").unwrap();
    assert_eq!(rm, Nullable::Value(4_294_967_295));
    let plain: Uint32 = serde_json::from_str("4294967295").unwrap();
    assert_eq!(plain, 4_294_967_295);
}
