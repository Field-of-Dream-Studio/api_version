use core::fmt::Display;
use proc_macro::{Delimiter, Group, Literal, Punct, Spacing, TokenStream, TokenTree};

use crate::fields::AttrLiteralFields;

pub enum HeadingLevel {
    H1,
    H2,
    #[allow(dead_code)]
    H3,
}

impl HeadingLevel {
    pub fn render(&self, title: impl Display, preamble: Option<&str>) -> String {
        let marker = match self {
            Self::H1 => "#",
            Self::H2 => "##",
            Self::H3 => "###",
        };
        match preamble {
            Some(text) => format!("{marker} {title}\n{text}\n\n"),
            None => format!("{marker} {title}\n\n"),
        }
    }
}

/// Build numbered Markdown sections, leaving escape and raw string handling to rustc.
#[derive(Default)]
pub(crate) struct Markdown {
    arguments: TokenStream,
    section_count: usize,
}

impl Markdown {
    pub fn push_section(&mut self, title: &str, entries: &AttrLiteralFields) {
        self.section_count += 1;
        let heading =
            HeadingLevel::H2.render(format_args!("{}. {title}", self.section_count), None);
        self.push_literal(Literal::string(&heading));
        for (label, value) in entries.iter() {
            self.push_literal(Literal::string(&format!("- **{label}** ")));
            self.push_literal(value.clone());
            self.push_literal(Literal::string("\n"));
        }
        self.push_literal(Literal::string("\n"));
    }

    fn push_literal(&mut self, literal: Literal) {
        self.arguments.extend([
            TokenTree::Literal(literal),
            TokenTree::Punct(Punct::new(',', Spacing::Alone)),
        ]);
    }

    pub fn into_constant(self) -> TokenStream {
        let mut output: TokenStream =
            "pub const MARKDOWN: &::core::primitive::str = ::core::concat!"
                .parse()
                .expect("fixed Markdown declaration");
        output.extend([
            TokenTree::Group(Group::new(Delimiter::Parenthesis, self.arguments)),
            TokenTree::Punct(Punct::new(';', Spacing::Alone)),
        ]);
        output
    }
}
