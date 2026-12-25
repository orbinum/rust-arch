// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! Orbinum's architecture rules, checked over a repository's Rust sources.
//!
//! ```text
//! source    reading a repository: its crates, their Rust files, their header and code
//! config    `arch.toml`: the repository's crates, their layers and their exceptions
//! rules     one rule per file, each turning a file (or a crate's files) into violations
//! check     every rule over one crate, and over the whole repository
//! cli       the `orbinum-arch` command
//! testing   fixtures for the unit tests (test builds only)
//! ```

#![forbid(unsafe_code)]

pub mod check;
pub mod cli;
pub mod config;
pub mod rules;
pub mod source;
#[cfg(test)]
mod testing;
