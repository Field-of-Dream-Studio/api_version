//! `scope!` checks become tests named `check_<goal>` beside `CLAIMS` and `MARKDOWN`.

#![deny(non_snake_case)]

pub fn first_match(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|&byte| byte == needle)
}

mod review {
    pub fn lookup() -> u8 {
        1
    }

    av::scope! {
        scope = [target = "first_match"],
        // `r#lookup` must generate `check_lookup` without colliding with `lookup`.
        goals = [r#lookup = "Returns the earliest index.", MARKDOWN = "The scope renders."],
        surfaces = [], assumptions = [],
        proof = [lookup = "Exercised by check_lookup.", MARKDOWN = "Exercised by check_MARKDOWN."],
        audit = [], findings = [], evidence = [], verdict = [status = "Open."],
        checks = [
            r#lookup = {
                assert_eq!(CLAIMS.len(), 9);
                assert_eq!(CLAIMS[1].label, av::ClaimLabel("goals"));
                assert_eq!(super::first_match(b"abcabc", b'b'), Some(1));
                assert_eq!(lookup(), 1);
            },
            MARKDOWN = { assert!(MARKDOWN.contains("first_match")); },
        ],
    }
}
