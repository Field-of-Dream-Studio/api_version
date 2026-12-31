use proc_macro::{Delimiter, Group, Ident, Literal, Span, TokenStream, TokenTree};

use crate::fields::{AttrFields, AttrTokenFields};
use crate::helper::{
    expect_end, expect_group_consume_return_inner, generate_compile_error, into_peekable_iter,
    parse_bracketed_token_fields, parse_fields_with, parse_string_literal_fields,
};
use crate::markdown::{HeadingLevel, Markdown};

/// Keep the source identifier for display and diagnostics, but match raw and plain names alike.
struct ClaimLabel(Ident);

impl ClaimLabel {
    fn key(&self) -> Ident {
        match self.0.to_string().strip_prefix("r#") {
            Some(name) => Ident::new(name, self.0.span()),
            None => self.0.clone(),
        }
    }
}

struct Claim {
    label: ClaimLabel,
    text: Literal,
}

type Entries = AttrFields<Claim>;

#[derive(Clone, Copy, PartialEq)]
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
    fn take_entries(self, sections: &mut AttrTokenFields) -> Result<Entries, TokenStream> {
        let mut body = into_peekable_iter(sections.take_required(self.key())?);
        let pairs = parse_string_literal_fields(&mut body)?;
        expect_end(&mut body, "expected a comma between scope entries")?;
        let entries = pairs
            .into_iter()
            .map(|(name, text)| {
                let label = ClaimLabel(name);
                (label.key(), Claim { label, text })
            })
            .collect::<Vec<_>>();
        Ok(entries.try_into()?)
    }
}

/// Expand the validated scope into structured claims and their Markdown rendering.
pub(super) fn expand(input: TokenStream) -> Result<TokenStream, TokenStream> {
    let (mut output, mut sections) = parse_sections(input)?;
    let claims = take_claims(&mut sections)?;
    let checks = sections.take_optional("checks");
    sections.reject_rest()?;
    let entries = |section| {
        claims
            .iter()
            .find_map(|(kind, entries)| (*kind == section).then_some(entries))
            .expect("required section in Section::ORDER")
    };
    let goals = entries(Section::Goals);
    let names = check_proof(entries(Section::Proof), goals)?;
    output.extend([TokenTree::Group(Group::new(
        Delimiter::Brace,
        claim_tokens(&claims),
    ))]);
    output.extend(render_markdown(&claims));
    if let Some(checks) = checks {
        output.extend(check_tests(checks, &names)?);
    }
    Ok(output)
}

/// The facade supplies its hygienic claim constructor before the user's sections.
fn parse_sections(input: TokenStream) -> Result<(TokenStream, AttrTokenFields), TokenStream> {
    let mut input = into_peekable_iter(input);
    let constructor = expect_group_consume_return_inner(
        &mut input,
        Delimiter::Parenthesis,
        "invoke scope! through the av crate",
    )?;
    let sections = AttrTokenFields::try_from(parse_bracketed_token_fields(&mut input)?)?;
    expect_end(&mut input, "expected a comma between scope sections")?;
    Ok((constructor, sections))
}

fn take_claims(sections: &mut AttrTokenFields) -> Result<Vec<(Section, Entries)>, TokenStream> {
    let mut claims = Vec::with_capacity(Section::ORDER.len());
    for &section in Section::ORDER {
        claims.push((section, section.take_entries(sections)?));
    }
    Ok(claims)
}

/// Return the goal keys once every goal has a proof and every proof names a goal.
fn check_proof(proof: &Entries, goals: &Entries) -> Result<Vec<String>, TokenStream> {
    if goals.is_empty() {
        return Err(generate_compile_error(
            Span::call_site(),
            "expected at least one goal",
        ));
    }
    let names: Vec<_> = goals.iter().map(|(name, _)| name.to_string()).collect();
    proof.reject_unknown(&names)?;
    for (name, goal) in goals.iter() {
        if !proof.contains(name.to_string()) {
            return Err(generate_compile_error(
                goal.label.0.span(),
                &format!("missing proof entry for goal `{name}`"),
            ));
        }
    }
    Ok(names)
}

/// Pass both the stable key and the display title to the facade's claim constructor.
fn claim_tokens(claims: &[(Section, Entries)]) -> TokenStream {
    let mut tokens = TokenStream::new();
    for (section, entries) in claims {
        let mut children = TokenStream::new();
        for (key, claim) in entries.iter() {
            children.extend([
                TokenTree::Literal(Literal::string(&key.to_string())),
                TokenTree::Literal(Literal::string(&claim.label.0.to_string())),
                TokenTree::Literal(claim.text.clone()),
            ]);
        }
        tokens.extend([
            TokenTree::Literal(Literal::string(section.key())),
            TokenTree::Literal(Literal::string(section.title())),
            TokenTree::Group(Group::new(Delimiter::Bracket, children)),
        ]);
    }
    tokens
}

fn render_markdown(claims: &[(Section, Entries)]) -> TokenStream {
    let mut markdown = Markdown::default();
    for (index, (section, entries)) in claims.iter().enumerate() {
        markdown.numbered_heading(HeadingLevel::H2, index + 1, section.title());
        for (_, entry) in entries.iter() {
            markdown.bullet(&entry.label.0.to_string(), entry.text.clone());
        }
        markdown.newline();
    }
    markdown.into_constant()
}

/// Generate a sibling test for each check, using the same label keys as goals and proofs.
fn check_tests(checks: TokenStream, goals: &[String]) -> Result<TokenStream, TokenStream> {
    let mut body = into_peekable_iter(checks);
    let fields = parse_fields_with(&mut body, |tokens| {
        expect_group_consume_return_inner(tokens, Delimiter::Brace, "expected a Rust check block")
    })?;
    expect_end(&mut body, "expected a comma between scope checks")?;
    let checks = AttrFields::try_from(
        fields
            .into_iter()
            .map(|(name, block)| (ClaimLabel(name).key(), block))
            .collect::<Vec<_>>(),
    )?;
    checks.reject_unknown(goals)?;
    let mut tests = TokenStream::new();
    for (goal, block) in checks {
        tests.extend(
            "#[cfg(test)] #[test] #[allow(non_snake_case)] fn"
                .parse::<TokenStream>()
                .expect("fixed test header"),
        );
        // The prefix keeps tests distinct from sibling items such as CLAIMS and MARKDOWN.
        tests.extend([
            TokenTree::Ident(Ident::new(&format!("check_{goal}"), goal.span())),
            TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenStream::new())),
            TokenTree::Group(Group::new(Delimiter::Brace, block)),
        ]);
    }
    Ok(tests)
}
