use proc_macro::TokenStream;

use crate::helper::generate_doc_attribute;
pub use crate::markdown::HeadingLevel;

pub enum ListStyle {
    Numbered,
    Bulleted,
}

/// A rustdoc section rendered as a titled list, e.g.
///
/// ```text
/// # Safety
/// The caller must uphold:
///
/// 1. first condition
/// 2. second condition
/// ```
///
/// Emitted as a single `#[doc = "..."]` attribute.
pub struct DocSection<'a> {
    pub title: &'a str,
    pub heading_level: HeadingLevel,
    pub preamble: Option<&'a str>,
    pub style: ListStyle,
    pub items: Vec<String>,
}

impl DocSection<'_> {
    pub fn render(&self) -> TokenStream {
        let mut doc = self.heading_level.render(self.title, self.preamble);
        for (index, item) in self.items.iter().enumerate() {
            match self.style {
                ListStyle::Numbered => doc.push_str(&format!("{}. {}\n", index + 1, item)),
                ListStyle::Bulleted => doc.push_str(&format!("- {}\n", item)),
            }
        }
        generate_doc_attribute(&doc)
    }
}
