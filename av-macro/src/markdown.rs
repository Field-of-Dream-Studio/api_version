use core::fmt::Display;
use proc_macro::{Delimiter, Group, Literal, Punct, Spacing, TokenStream, TokenTree};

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

/// Build Markdown from literal fragments, leaving escape and raw string handling to rustc.
#[derive(Default)]
pub(crate) struct Markdown {
    arguments: TokenStream,
}

impl Markdown {
    pub fn numbered_heading(&mut self, level: HeadingLevel, number: usize, title: &str) {
        let heading = level.render(format_args!("{number}. {title}"), None);
        self.push_literal(Literal::string(&heading));
    }

    pub fn bullet(&mut self, title: &str, value: Literal) {
        self.push_literal(Literal::string(&format!("- **{title}** ")));
        self.push_literal(value);
        self.newline();
    }

    pub fn newline(&mut self) {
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
