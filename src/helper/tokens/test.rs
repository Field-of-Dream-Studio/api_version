use super::decode_string;

#[test]
fn an_ordinary_string_resolves_its_escapes() {
    let source = r#""a\n\t\\\"\'\0\x41\u{1F6_00}""#;
    assert_eq!(decode_string(source).unwrap(), "a\n\t\\\"'\0A\u{1F600}");
}

#[test]
fn a_line_continuation_skips_the_leading_whitespace_of_the_next_line() {
    assert_eq!(decode_string("\"a \\\n     b\"").unwrap(), "a b");
}

#[test]
fn a_raw_string_keeps_its_content() {
    assert_eq!(decode_string(r#"r"a\n""#).unwrap(), r"a\n");
    assert_eq!(decode_string(r##"r#"say "hi""#"##).unwrap(), r#"say "hi""#);
}

#[test]
fn suffixes_byte_strings_and_bad_escapes_are_rejected() {
    for source in [
        r#""a"x"#,
        r#"r"a"x"#,
        r#"b"a""#,
        r#"c"a""#,
        r#""\q""#,
        r#""\x80""#,
        "1",
    ] {
        assert_eq!(decode_string(source), None, "{source}");
    }
}
