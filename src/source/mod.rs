// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! Reading a repository's sources.
//!
//! ```text
//! rust_file       RustFile: one file's crate-relative path, its lines, its header
//! rust_files      every `.rs` file under a directory, sorted
//! code_only       a line with its string and character literals blanked out
//! item_of         the item a line declares: its visibility, keyword and name
//! named_paths     the `crate`, `self` and `super` paths of some code, from the root
//! tests_start     where a file's inline `mod tests` begins
//! tests_end       where it ends
//! has_behaviour   whether code holds a `fn` with a body
//! crate_paths     every crate of a repository, by its path from the root
//! ```

mod code_only;
mod crate_paths;
mod has_behaviour;
mod item_of;
mod named_paths;
mod rust_file;
mod rust_files;
mod tests_end;
mod tests_start;

pub use code_only::code_only;
pub use crate_paths::crate_paths;
pub use has_behaviour::has_behaviour;
pub use item_of::item_of;
pub use named_paths::named_paths;
pub use rust_file::RustFile;
pub use rust_files::rust_files;
pub use tests_end::tests_end;
pub use tests_start::tests_start;
