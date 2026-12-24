//! Behaviour contract for the settings loader. This file is byte-identical in
//! `before/` and `after/`; the dependency upgrade must not require editing it.

use a_major_settings::{load_settings, Setting};

fn setting(key: &str, value: &str) -> Setting {
    Setting {
        key: key.to_string(),
        value: value.to_string(),
    }
}

#[test]
fn parses_simple_settings() {
    let loaded = load_settings("host = localhost\nport=8080\n").unwrap();
    assert_eq!(
        loaded,
        vec![setting("host", "localhost"), setting("port", "8080")]
    );
}

#[test]
fn skips_blank_lines_and_comments() {
    let loaded = load_settings("# top\n\n  # indented comment\nname=app\n   \n").unwrap();
    assert_eq!(loaded, vec![setting("name", "app")]);
}

#[test]
fn duplicate_key_keeps_first_position_and_last_value() {
    let loaded = load_settings("a=1\nb=2\na=3\n").unwrap();
    assert_eq!(loaded, vec![setting("a", "3"), setting("b", "2")]);
}

#[test]
fn empty_value_is_allowed() {
    let loaded = load_settings("flag=\n").unwrap();
    assert_eq!(loaded, vec![setting("flag", "")]);
}

#[test]
fn missing_separator_reports_stable_message() {
    assert_eq!(
        load_settings("ok=1\nbroken line\n"),
        Err("line 2: missing '='".to_string())
    );
}

#[test]
fn empty_key_reports_stable_message() {
    assert_eq!(
        load_settings("\n=value\n"),
        Err("line 2: empty key".to_string())
    );
}

#[test]
fn comment_lines_count_toward_line_numbers() {
    assert_eq!(
        load_settings("# c\n# c\nnope\n"),
        Err("line 3: missing '='".to_string())
    );
}
