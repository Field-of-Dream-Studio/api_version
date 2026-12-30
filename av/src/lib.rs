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

pub use av_macro::{author, cite, panics, safety, scope, ver, verlog};
