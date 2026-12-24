//! Settings loader. Its public API and behaviour are the contract that must
//! survive the `a_major_kv` dependency upgrade from 1.x to 2.x.
//!
//! Migration adapter: the 2.x parser renamed `parse_pairs` to
//! `parse_entries`, returns `Entry` structs, and reports a structured
//! `KvError`. This module translates 2.x results back into the 1.x-era
//! shapes and messages that callers of [`load_settings`] rely on, so the
//! public contract does not change.

use a_major_kv::KvError;

/// One loaded setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    /// Setting name.
    pub key: String,
    /// Setting value (may be empty).
    pub value: String,
}

/// Translate a structured 2.x error into the stable 1.x-era message.
fn legacy_message(err: KvError) -> String {
    match err {
        KvError::MissingSeparator { line } => format!("line {line}: missing '='"),
        KvError::EmptyKey { line } => format!("line {line}: empty key"),
        // `KvError` is `#[non_exhaustive]`: keep unknown future variants
        // readable instead of panicking.
        other => format!("line {}: {}", other.line(), other),
    }
}

/// Load `key=value` settings in source order.
///
/// Blank lines and `#` comments are ignored. If a key appears more than once,
/// the last value wins and the key keeps the position of its first appearance.
///
/// # Errors
///
/// Returns `"line N: missing '='"` or `"line N: empty key"` for malformed input.
pub fn load_settings(input: &str) -> Result<Vec<Setting>, String> {
    let entries = a_major_kv::parse_entries(input).map_err(legacy_message)?;
    let mut settings: Vec<Setting> = Vec::new();
    for entry in entries {
        match settings.iter_mut().find(|s| s.key == entry.key) {
            Some(existing) => existing.value = entry.value,
            None => settings.push(Setting {
                key: entry.key,
                value: entry.value,
            }),
        }
    }
    Ok(settings)
}
