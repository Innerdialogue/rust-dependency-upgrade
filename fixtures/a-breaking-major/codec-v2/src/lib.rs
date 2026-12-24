//! `a_major_kv_v2`: the same `key=value` line parser after a breaking 2.0 release.
//!
//! Breaking changes versus 1.x:
//! - `parse_pairs` was renamed to `parse_entries`.
//! - Successful results are `Entry` structs instead of `(String, String)` tuples.
//! - Failures are a structured `KvError` enum instead of a `String` message.

use std::fmt;

/// One parsed `key=value` entry with trimmed key and value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Trimmed key.
    pub key: String,
    /// Trimmed value (may be empty).
    pub value: String,
}

/// Structured parse failure carrying the 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum KvError {
    /// The line had no `=` separator.
    MissingSeparator {
        /// 1-based line number.
        line: usize,
    },
    /// The key was empty after trimming.
    EmptyKey {
        /// 1-based line number.
        line: usize,
    },
}

impl KvError {
    /// 1-based line number where parsing failed.
    pub fn line(&self) -> usize {
        match self {
            KvError::MissingSeparator { line } | KvError::EmptyKey { line } => *line,
        }
    }
}

impl fmt::Display for KvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KvError::MissingSeparator { line } => write!(f, "missing separator on line {line}"),
            KvError::EmptyKey { line } => write!(f, "empty key on line {line}"),
        }
    }
}

impl std::error::Error for KvError {}

/// Parse `key=value` lines into [`Entry`] values.
///
/// Blank lines and lines whose first non-whitespace character is `#` are
/// skipped. Keys and values are trimmed.
///
/// # Errors
///
/// Returns [`KvError::MissingSeparator`] or [`KvError::EmptyKey`].
pub fn parse_entries(input: &str) -> Result<Vec<Entry>, KvError> {
    let mut entries = Vec::new();
    for (index, raw) in input.lines().enumerate() {
        let line = index + 1;
        let text = raw.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let Some((key, value)) = text.split_once('=') else {
            return Err(KvError::MissingSeparator { line });
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(KvError::EmptyKey { line });
        }
        entries.push(Entry {
            key: key.to_string(),
            value: value.trim().to_string(),
        });
    }
    Ok(entries)
}
