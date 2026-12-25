// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! The `orbinum-arch` command.
//!
//! ```text
//! options   Options: the root and the crates the arguments name
//! run       the command: what it prints and its exit code
//! ```

mod options;
mod run;

pub use options::Options;
pub use run::run;
