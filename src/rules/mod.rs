// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! The rules, one per file. Each reads files and returns what it found wrong, nothing when
//! the files follow it.
//!
//! ```text
//! violation        Violation: the file, the line, the rule and what is wrong
//! header           a file opens with its `//!` header, after its license preamble
//! comments         no comment but the header: no `///`, `//` or `/* */`
//! barrels          `lib.rs`, `main.rs` and `mod.rs` hold no item (a binary's `main`
//!                  excepted)
//! responsibility   a source file holds one public item (constants and aliases excepted)
//! layers           a layer imports only from lower layers, never from the crate root
//! inline_tests     a source file with behaviour ends with its `#[cfg(test)] mod tests`
//! mirror           unit tests mirror `src/`, and every file with behaviour has one
//! forbid_unsafe    the crate root forbids `unsafe`
//! test_layout      `tests/` holds the folders its test style asks for, and no loose file
//! ```

mod barrels;
mod comments;
mod forbid_unsafe;
mod header;
mod inline_tests;
mod layers;
mod mirror;
mod responsibility;
mod test_layout;
mod violation;

pub use barrels::barrels;
pub use comments::comments;
pub use forbid_unsafe::forbid_unsafe;
pub use header::header;
pub use inline_tests::inline_tests;
pub use layers::layers;
pub use mirror::mirror;
pub use responsibility::responsibility;
pub use test_layout::test_layout;
pub use violation::Violation;
