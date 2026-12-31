/// Ordered claims, stored as a static slice by [`crate::scope!`].
pub type Claims = &'static [Claim];

/// A key unique among siblings. Goals and their proofs share a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClaimLabel(pub &'static str);

/// A section or entry in a verification scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claim {
    /// The identifier used for matching, without a raw `r#` prefix.
    pub label: ClaimLabel,
    /// Display text, without numbering or Markdown formatting.
    pub title: &'static str,
    pub content: ClaimSection,
}

/// A leaf holds the original string value; a section holds its ordered entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimSection {
    Text(&'static str),
    Children(Claims),
}

// Resolve the types through `$crate` even if a caller renames the av dependency.
#[doc(hidden)]
#[macro_export]
macro_rules! __av_claims {
    ($($key:literal $title:literal [$($label:literal $name:literal $text:literal)*])*) => {
        pub const CLAIMS: $crate::Claims = &[
            $($crate::Claim {
                label: $crate::ClaimLabel($key),
                title: $title,
                content: $crate::ClaimSection::Children(&[
                    $($crate::Claim {
                        label: $crate::ClaimLabel($label),
                        title: $name,
                        content: $crate::ClaimSection::Text($text),
                    },)*
                ]),
            },)*
        ];
    };
}
