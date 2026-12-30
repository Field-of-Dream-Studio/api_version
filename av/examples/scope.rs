/// Index of the first byte equal to `needle`.
pub fn first_match(bytes: &[u8], needle: u8) -> Option<usize> {
    bytes.iter().position(|byte| *byte == needle)
}

// One `scope!` per module. It expands to `MARKDOWN` and one test per `checks` entry.
mod first_match_review {
    av::scope! {
        scope = [
            entry = "first_match in av/examples/scope.rs.",
            domain = "Any byte slice and any needle.",
        ],
        goals = [
            in_bounds = "A returned index is smaller than the slice length.",
            earliest = "No earlier byte equals the needle.",
        ],
        surfaces = [
            input = "The caller controls the slice and the needle.",
            output = "The caller receives the index or None.",
        ],
        assumptions = [
            iteration = "The slice iterator visits indices in order.",
        ],
        proof = [
            in_bounds = "position counts visited elements, and a slice iterator visits at most len of them.",
            earliest = "Open. The check below covers one slice. A proof needs every slice.",
        ],
        audit = [
            panics = "Inspect the closure and the iterator for reachable panics.",
        ],
        findings = [],
        evidence = [
            consumer = "Run cargo test --example scope and record the result of earliest.",
        ],
        verdict = [
            status = "Not enough information to prove safe.",
        ],
        checks = [
            earliest = {
                assert_eq!(super::first_match(b"abcabc", b'b'), Some(1));
            },
        ],
    }
}

fn main() {
    print!("{}", first_match_review::MARKDOWN);
}
