//! Wire framing built on `c_feature_frame`.
//!
//! Naive upgrade: the dependency was bumped to 2.x, but the `[features]`
//! table still forwards the removed `checksum` feature.

/// Frame `payload` for transmission.
pub fn wire_frame(payload: &str) -> String {
    c_feature_frame::encode(payload)
}

/// Whether `frame` carries a valid digest.
pub fn wire_verify(frame: &str) -> bool {
    c_feature_frame::verify(frame)
}
