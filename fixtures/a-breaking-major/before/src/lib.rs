//! Settings loader. Its public API and behaviour are the contract that must
//! survive the `a_major_kv` dependency upgrade from 1.x to 2.x.

/// One loaded setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    /// Setting name.
    pub key: String,
    /// Setting value (may be empty).
    pub value: String,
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
    let pairs = a_major_kv::parse_pairs(input)?;
    let mut settings: Vec<Setting> = Vec::new();
    for (key, value) in pairs {
        match settings.iter_mut().find(|s| s.key == key) {
            Some(existing) => existing.value = value,
            None => settings.push(Setting { key, value }),
        }
    }
    Ok(settings)
}
