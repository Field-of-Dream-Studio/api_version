//! # av — attribute macros for API documentation
//!
//! A suite of five attribute macros that document API contracts the type system
//! cannot express. Each macro renders a structured rustdoc section on the item it
//! decorates.
//!
//! | Macro | Section | Purpose |
//! |---|---|---|
//! | [`macro@ver`]     | Version History (current)    | The current version of this API |
//! | [`macro@verlog`]  | Version History (historical) | A past version entry |
//! | [`macro@safety`]  | Safety                       | What the caller must uphold for `unsafe fn` |
//! | [`macro@panics`]  | Panics                       | When and why the function panics |
//! | [`macro@author`]  | Authors                      | Who owns this API |
//!
//! ## Cargo features
//!
//! - `deprecated_for_unstable` (off by default) — when enabled,
//!   `#[ver(unstable, ...)]` also emits a `#[deprecated]` attribute with an
//!   `[UNSTABLE]` note prefix, so callers of unstable APIs get a compiler warning.

mod claim;

pub use av_macro::{author, cite, panics, safety, ver, verlog};
pub use claim::{Claim, ClaimLabel, ClaimSection, Claims};

#[doc(hidden)]
pub use av_macro::scope as __av_scope;

/// Declare a verification scope inside a Rust module. Use one invocation per module.
///
/// `CLAIMS` is a [`Claims`] slice in section order. Each section has a stable
/// [`ClaimLabel`], a display title and [`ClaimSection::Children`] in source order.
/// Entries hold [`ClaimSection::Text`]. `MARKDOWN` is a numbered rendering of
/// the same data.
///
/// The nine required sections (`scope`, `goals`, `surfaces`, `assumptions`,
/// `proof`, `audit`, `findings`, `evidence`, `verdict`) accept named string
/// literals, in any order. Goal labels are unique and there is at least one.
/// Each goal needs a matching proof entry, which may describe an open obligation.
///
/// An optional `checks = [goal = { ... }]` section turns each block into a
/// Cargo test named `check_<goal>`, beside `CLAIMS` and `MARKDOWN`. Every
/// check must name a goal. Checks are not part of either constant.
///
/// ```
/// mod lookup_review {
///     av::scope! {
///         scope = [target = "Attribute lookup"],
///         goals = [bounds = "Every returned index is within the attribute list."],
///         surfaces = [input = "Ordered outer attributes from rustc"],
///         assumptions = [iteration = "The collection stays fixed during lookup."],
///         proof = [bounds = "Induction on the visited prefix, assuming iteration."],
///         audit = [errors = "Inspect removal after duplicate detection."],
///         findings = [],
///         evidence = [model = "attribute_lookup.smt2"],
///         verdict = [status = "Requires additional evidence for generated code."],
///     }
/// }
/// assert_eq!(lookup_review::CLAIMS[1].label, av::ClaimLabel("goals"));
/// assert!(lookup_review::MARKDOWN.contains("Every returned index"));
/// assert!(lookup_review::MARKDOWN.starts_with("## 1. Scope\n\n- **target** Attribute lookup\n"));
/// ```
///
/// A proof entry must refer to a declared goal.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "Lookup is in bounds."], surfaces = [],
///     assumptions = [], proof = [bound = "Open."], audit = [],
///     findings = [], evidence = [], verdict = [],
/// }
/// ```
///
/// Every goal needs a proof entry.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "Lookup is in bounds."], surfaces = [],
///     assumptions = [], proof = [], audit = [],
///     findings = [], evidence = [], verdict = [],
/// }
/// ```
///
/// At least one goal is required.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [], surfaces = [], assumptions = [], proof = [],
///     audit = [], findings = [], evidence = [], verdict = [],
/// }
/// ```
///
/// Every section is required, and unknown sections are rejected.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "In bounds."], surfaces = [],
///     assumptions = [], proof = [bounds = "Open."], audit = [],
///     findings = [], evidence = [],
/// }
/// ```
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "In bounds."], surfaces = [],
///     assumptions = [], proof = [bounds = "Open."], audit = [],
///     findings = [], evidence = [], verdict = [], notes = [],
/// }
/// ```
///
/// A check must name a declared goal.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "In bounds."], surfaces = [],
///     assumptions = [], proof = [bounds = "Open."], audit = [],
///     findings = [], evidence = [], verdict = [],
///     checks = [bound = { assert!(true); }],
/// }
/// ```
///
/// Goal labels are unique, including raw spellings of the same identifier.
///
/// ```compile_fail
/// av::scope! {
///     scope = [], goals = [bounds = "In bounds.", r#bounds = "Again."], surfaces = [],
///     assumptions = [], proof = [bounds = "Open."], audit = [],
///     findings = [], evidence = [], verdict = [],
/// }
/// ```
#[macro_export]
macro_rules! scope {
    ($($input:tt)*) => {
        $crate::__av_scope! { ($crate::__av_claims!) $($input)* }
    };
}
