use proc_macro::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};

use crate::fields::{AttrFields, AttrLiteralFields, AttrTokenFields};
use crate::helper::{
    expect_end, expect_group_consume_return_inner, generate_compile_error, into_peekable_iter,
    parse_bracketed_token_fields, parse_fields_with, parse_string_literal_fields,
};
use crate::markdown::Markdown;

#[derive(Clone, Copy)]
enum Section {
    Scope,
    Goals,
    Surfaces,
    Assumptions,
    Proof,
    Audit,
    Findings,
    Evidence,
    Verdict,
}

impl Section {
    const ORDER: &'static [Self] = &[
        Self::Scope,
        Self::Goals,
        Self::Surfaces,
        Self::Assumptions,
        Self::Proof,
        Self::Audit,
        Self::Findings,
        Self::Evidence,
        Self::Verdict,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Scope => "Scope",
            Self::Goals => "Security Goals",
            Self::Surfaces => "Attack Surface Model",
            Self::Assumptions => "Assumptions",
            Self::Proof => "Proof",
            Self::Audit => "Audit-Side Checks",
            Self::Findings => "Unsafe Findings",
            Self::Evidence => "Required Evidence",
            Self::Verdict => "Final Verdict",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Scope => "scope",
            Self::Goals => "goals",
            Self::Surfaces => "surfaces",
            Self::Assumptions => "assumptions",
            Self::Proof => "proof",
            Self::Audit => "audit",
            Self::Findings => "findings",
            Self::Evidence => "evidence",
            Self::Verdict => "verdict",
        }
    }

    /// Remove a required section and parse its `entry = "text"` pairs.
    fn take_entries(
        self,
        sections: &mut AttrTokenFields,
    ) -> Result<AttrLiteralFields, TokenStream> {
        let mut body = into_peekable_iter(sections.take_required(self.key())?);
        let entries = AttrLiteralFields::try_from(parse_string_literal_fields(&mut body)?)?;
        expect_end(&mut body, "expected a comma between scope entries")?;
        Ok(entries)
    }
}

/// Expand `scope!` into a `MARKDOWN` constant that renders the nine sections, and one test per
/// optional `checks` entry.
pub(super) fn expand(input: TokenStream) -> Result<TokenStream, TokenStream> {
    let mut sections = parse_sections(input)?;
    // Resolve goals before rendering so proof validation is independent of display order.
    let goals = Section::Goals.take_entries(&mut sections)?;
    let names = goal_names(&goals)?;
    let mut markdown = Markdown::default();
    for &section in Section::ORDER {
        let entries = match section {
            Section::Goals => &goals,
            _ => &section.take_entries(&mut sections)?,
        };
        if matches!(section, Section::Proof) {
            check_proof(entries, &names)?;
        }
        markdown.push_section(section.title(), entries);
    }
    let checks = sections.take_optional("checks");
    sections.reject_rest()?;
    let mut output = markdown.into_constant();
    if let Some(checks) = checks {
        output.extend(check_tests(checks, &names)?);
    }
    Ok(output)
}

/// Parse `name = [ ... ]` sections, rejecting duplicate names.
fn parse_sections(input: TokenStream) -> Result<AttrTokenFields, TokenStream> {
    let mut input = into_peekable_iter(input);
    let sections = AttrTokenFields::try_from(parse_bracketed_token_fields(&mut input)?)?;
    expect_end(&mut input, "expected a comma between scope sections")?;
    Ok(sections)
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

/// One `#[test] fn check_<goal>() { ... }` per `goal = { ... }` entry. Every entry names a goal.
fn check_tests(checks: TokenStream, goals: &[String]) -> Result<TokenStream, TokenStream> {
    let mut body = into_peekable_iter(checks);
    let checks = AttrFields::try_from(parse_fields_with(&mut body, |tokens| {
        expect_group_consume_return_inner(tokens, Delimiter::Brace, "expected a Rust check block")
    })?)?;
    expect_end(&mut body, "expected a comma between scope checks")?;
    checks.reject_unknown(goals)?;
    let mut tests = TokenStream::new();
    for (goal, block) in checks {
        tests.extend(
            "#[cfg(test)] #[test] #[allow(non_snake_case)] fn"
                .parse::<TokenStream>()
                .expect("fixed test header"),
        );
        // The prefix keeps a goal named like an item beside the scope, or like `MARKDOWN`, from
        // colliding with it.
        let name = format!("check_{}", goal.to_string().trim_start_matches("r#"));
        tests.extend([
            TokenTree::Ident(Ident::new(&name, goal.span())),
            TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenStream::new())),
            TokenTree::Group(Group::new(Delimiter::Brace, block)),
        ]);
    }
    Ok(tests)
}
