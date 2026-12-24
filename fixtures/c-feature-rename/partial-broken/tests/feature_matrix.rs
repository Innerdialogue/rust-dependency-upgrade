//! Feature-matrix contract for wire framing. Byte-identical in `broken/`
//! and `fixed/`. Run it once per matrix leg:
//!   cargo test
//!   cargo test --no-default-features
//!   cargo test --all-features
//!   cargo test --features checksum

use c_feature_wire_partial::{wire_frame, wire_verify};

#[cfg(feature = "checksum")]
#[test]
fn checksum_feature_appends_digest_and_verifies() {
    let frame = wire_frame("abc");
    assert_eq!(frame, "abc*26");
    assert!(wire_verify(&frame));
    assert!(!wire_verify("abc*00"));
}

#[cfg(not(feature = "checksum"))]
#[test]
fn without_checksum_feature_payload_is_unchanged() {
    assert_eq!(wire_frame("abc"), "abc");
    assert!(!wire_verify("abc*26"));
}
