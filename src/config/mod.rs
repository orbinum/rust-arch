// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `arch.toml`: what a repository declares about itself.
//!
//! ```text
//! arch_config     ArchConfig: the crates to check and the ones to leave alone
//! crate_config    CrateConfig: one crate's test style, layers and exceptions
//! test_style      TestStyle: where a crate keeps its unit tests
//! parse_config    an ArchConfig from the text of `arch.toml`, its presets applied
//! load_config     an ArchConfig from a repository's root
//! matches_path    whether a crate's path matches an `ignore` pattern
//! ```

mod arch_config;
mod crate_config;
mod load_config;
mod matches_path;
mod parse_config;
mod test_style;

pub use arch_config::ArchConfig;
pub use crate_config::CrateConfig;
pub use load_config::load_config;
pub use matches_path::matches_path;
pub use parse_config::parse_config;
pub use test_style::TestStyle;
