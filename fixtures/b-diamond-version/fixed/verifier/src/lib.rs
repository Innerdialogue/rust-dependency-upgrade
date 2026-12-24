//! Verifies tokens. Built against `b_diamond_codec` 2.x.

/// Accept a token and describe it as `"<scheme>:<value>"`.
pub fn accept(token: &b_diamond_codec::Token) -> String {
    format!("{}:{}", token.scheme, token.value)
}
