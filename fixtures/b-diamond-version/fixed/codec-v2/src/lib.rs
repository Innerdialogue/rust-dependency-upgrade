//! `b_diamond_codec` 2.x: a token that also records its scheme (breaking change:
//! the tuple struct became a struct with named fields).

/// Authentication token issued by the issuer and checked by the verifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The raw token value.
    pub value: String,
    /// Authentication scheme, e.g. `"bearer"`.
    pub scheme: &'static str,
}

impl Token {
    /// The raw token value.
    pub fn value(&self) -> &str {
        &self.value
    }
}
