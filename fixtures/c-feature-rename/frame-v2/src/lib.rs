//! `c_feature_frame` 2.x: frames a payload, optionally appending a digest.
//!
//! Feature changes versus 1.x: `checksum` was renamed to `digest` and split
//! into `digest-encode` (append) and `digest-verify` (check).

/// Sum of all bytes, wrapping at 256.
pub fn checksum(payload: &str) -> u8 {
    payload.bytes().fold(0u8, |acc, b| acc.wrapping_add(b))
}

/// Frame `payload`. With `digest-encode` the result is `"payload*XX"`;
/// without it, the payload is returned unchanged.
pub fn encode(payload: &str) -> String {
    #[cfg(feature = "digest-encode")]
    {
        format!("{payload}*{:02x}", checksum(payload))
    }
    #[cfg(not(feature = "digest-encode"))]
    {
        payload.to_string()
    }
}

/// Check a frame produced by [`encode`].
///
/// Returns `false` when the `digest-verify` feature is disabled, because no
/// digest support was compiled in.
pub fn verify(frame: &str) -> bool {
    #[cfg(feature = "digest-verify")]
    {
        match frame.rsplit_once('*') {
            Some((payload, hex)) => format!("{:02x}", checksum(payload)) == hex,
            None => false,
        }
    }
    #[cfg(not(feature = "digest-verify"))]
    {
        let _ = frame;
        false
    }
}
