//! Wire framing built on `c_feature_frame`.
//!
//! Partial upgrade: the public feature is kept, but it forwards only to the
//! encode half of the split 2.x feature. Frames still get a digest, yet
//! verification can never confirm it because the verify half is not enabled.

/// Frame `payload` for transmission.
pub fn wire_frame(payload: &str) -> String {
    c_feature_frame::encode(payload)
}

/// Whether `frame` carries a valid digest.
pub fn wire_verify(frame: &str) -> bool {
    c_feature_frame::verify(frame)
}
