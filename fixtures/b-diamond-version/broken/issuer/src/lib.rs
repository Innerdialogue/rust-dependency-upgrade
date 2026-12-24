//! Issues tokens. Still built against `b_diamond_codec` 1.x.

/// Issue a bearer token for `subject`.
pub fn issue(subject: &str) -> b_diamond_codec::Token {
    b_diamond_codec::Token(format!("tok-{subject}"))
}
