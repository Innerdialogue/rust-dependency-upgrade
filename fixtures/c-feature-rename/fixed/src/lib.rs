//! Wire framing built on `c_feature_frame`.
//!
//! Migrated upgrade: the public `checksum` feature is kept for downstream
//! users, and now forwards to the 2.x `digest` feature, which enables both
//! `digest-encode` and `digest-verify`.

/// Frame `payload` for transmission.
pub fn wire_frame(payload: &str) -> String {
    c_feature_frame::encode(payload)
}

/// Whether `frame` carries a valid digest.
pub fn wire_verify(frame: &str) -> bool {
    c_feature_frame::verify(frame)
}
