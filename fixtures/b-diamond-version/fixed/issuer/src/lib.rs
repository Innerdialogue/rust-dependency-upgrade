//! Issues tokens. Migrated to `b_diamond_codec` 2.x together with the verifier.

/// Issue a bearer token for `subject`.
pub fn issue(subject: &str) -> b_diamond_codec::Token {
    b_diamond_codec::Token {
        value: format!("tok-{subject}"),
        scheme: "bearer",
    }
}
