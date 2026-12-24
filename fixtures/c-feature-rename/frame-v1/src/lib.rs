//! `c_feature_frame` 1.x: frames a payload, optionally appending a checksum.

/// Sum of all bytes, wrapping at 256.
pub fn checksum(payload: &str) -> u8 {
    payload.bytes().fold(0u8, |acc, b| acc.wrapping_add(b))
}

/// Frame `payload`. With the `checksum` feature (on by default) the result is
/// `"payload*XX"`; without it, the payload is returned unchanged.
pub fn encode(payload: &str) -> String {
    #[cfg(feature = "checksum")]
    {
        format!("{payload}*{:02x}", checksum(payload))
    }
    #[cfg(not(feature = "checksum"))]
    {
        payload.to_string()
    }
}
