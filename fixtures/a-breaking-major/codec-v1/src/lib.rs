//! `a_major_kv_v1`: a tiny `key=value` line parser (v1 API).
//!
//! v1 contract: returns trimmed `(key, value)` pairs in source order and
//! reports failures as free-form `String` messages of the form
//! `"line N: <reason>"`.

/// Parse `key=value` lines.
///
/// Blank lines and lines whose first non-whitespace character is `#` are
/// skipped. Keys and values are trimmed.
///
/// # Errors
///
/// Returns `"line N: missing '='"` or `"line N: empty key"`, where `N` is the
/// 1-based line number in `input`.
pub fn parse_pairs(input: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::new();
    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {line_no}: missing '='"));
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("line {line_no}: empty key"));
        }
        pairs.push((key.to_string(), value.trim().to_string()));
    }
    Ok(pairs)
}
