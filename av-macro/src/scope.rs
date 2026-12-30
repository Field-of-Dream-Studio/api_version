use proc_macro::{Delimiter, Group, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

use crate::fields::{AttrLiteralFields, AttrTokenFields};
use crate::helper::{
    expect_end, generate_compile_error, into_peekable_iter, parse_bracketed_token_fields,
    parse_string_literal_fields,
};

/// The nine required sections, in rendering order, with their Markdown headings.
const SECTIONS: [(&str, &str); 9] = [
    ("scope", "1. Scope"),
    ("goals", "2. Security Goals"),
    ("surfaces", "3. Attack Surface Model"),
    ("assumptions", "4. Assumptions"),
    ("proof", "5. Proof"),
    ("audit", "6. Audit-Side Checks"),
    ("findings", "7. Unsafe Findings"),
    ("evidence", "8. Required Evidence"),
    ("verdict", "9. Final Verdict"),
];

/// Expand `scope!` into a `MARKDOWN` constant that renders the nine sections.
pub(super) fn expand(input: TokenStream) -> Result<TokenStream, TokenStream> {
    let mut sections = parse_sections(input)?;
    let mut markdown = TokenStream::new();
    let mut goals = Vec::new();
    for (key, heading) in SECTIONS {
        let entries = take_entries(&mut sections, key)?;
        match key {
            "goals" => goals = goal_names(&entries)?,
            "proof" => check_proof(&entries, &goals)?,
            _ => {}
        }
        render_section(&mut markdown, heading, entries);
    }
    sections.reject_rest()?;
    Ok(markdown_constant(markdown))
}

/// Parse `name = [ ... ]` sections, rejecting duplicate names.
fn parse_sections(input: TokenStream) -> Result<AttrTokenFields, TokenStream> {
    let mut input = into_peekable_iter(input);
    let sections = AttrTokenFields::try_from(parse_bracketed_token_fields(&mut input)?)?;
    expect_end(&mut input, "expected a comma between scope sections")?;
    Ok(sections)
}

/// Remove a required section and parse its `entry = "text"` pairs.
fn take_entries(
    sections: &mut AttrTokenFields,
    key: &str,
) -> Result<AttrLiteralFields, TokenStream> {
    let mut body = into_peekable_iter(sections.take_required(key)?);
    let entries = AttrLiteralFields::try_from(parse_string_literal_fields(&mut body)?)?;
    expect_end(&mut body, "expected a comma between scope entries")?;
    Ok(entries)
}

/// The goal names, which must not be empty.
fn goal_names(goals: &AttrLiteralFields) -> Result<Vec<String>, TokenStream> {
    if goals.is_empty() {
        return Err(generate_compile_error(
            Span::call_site(),
            "expected at least one goal",
        ));
    }
    Ok(goals.iter().map(|(name, _)| name.to_string()).collect())
}

/// Every proof entry names a goal, and every goal has a proof entry.
fn check_proof(proof: &AttrLiteralFields, goals: &[String]) -> Result<(), TokenStream> {
    proof.reject_unknown(goals)?;
    match goals.iter().find(|goal| !proof.contains(goal)) {
        Some(goal) => Err(generate_compile_error(
            Span::call_site(),
            &format!("missing proof entry for goal `{goal}`"),
        )),
        None => Ok(()),
    }
}

/// Append one section as `concat!` arguments: a heading and one bullet per entry.
fn render_section(markdown: &mut TokenStream, heading: &str, entries: AttrLiteralFields) {
    push_literal(markdown, Literal::string(&format!("## {heading}\n\n")));
    for (label, value) in entries {
        push_literal(markdown, Literal::string(&format!("- **{label}** ")));
        // Pass the original literal to concat! so rustc decodes escapes and raw strings.
        push_literal(markdown, value);
        push_literal(markdown, Literal::string("\n"));
    }
    push_literal(markdown, Literal::string("\n"));
}

/// `pub const MARKDOWN: &str = concat!(...);`
fn markdown_constant(markdown: TokenStream) -> TokenStream {
    let mut output: TokenStream = "pub const MARKDOWN: &::core::primitive::str = ::core::concat!"
        .parse()
        .expect("fixed scope declaration");
    output.extend([
        TokenTree::Group(Group::new(Delimiter::Parenthesis, markdown)),
        TokenTree::Punct(Punct::new(';', Spacing::Alone)),
    ]);
    output
}

fn push_literal(arguments: &mut TokenStream, literal: Literal) {
    arguments.extend([
        TokenTree::Literal(literal),
        TokenTree::Punct(Punct::new(',', Spacing::Alone)),
    ]);
}
