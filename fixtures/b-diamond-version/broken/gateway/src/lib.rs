//! Gateway: issues a token and immediately verifies it. The token type
//! crosses the public boundary between issuer and verifier, so both must be
//! built against the same `b_diamond_codec` version.

/// Issue a token for `subject` and return the verifier's description of it.
pub fn authenticate(subject: &str) -> String {
    let token = b_diamond_broken_issuer::issue(subject);
    b_diamond_broken_verifier::accept(&token)
}

#[cfg(test)]
mod tests {
    #[test]
    fn issued_token_is_accepted() {
        assert_eq!(super::authenticate("alice"), "bearer:tok-alice");
    }
}
