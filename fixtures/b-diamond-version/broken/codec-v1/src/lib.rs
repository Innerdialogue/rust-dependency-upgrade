//! `b_diamond_codec` 1.x: an opaque bearer token (tuple struct).

/// Authentication token issued by the issuer and checked by the verifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token(pub String);

impl Token {
    /// The raw token value.
    pub fn value(&self) -> &str {
        &self.0
    }
}
