// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! The rules, run.
//!
//! ```text
//! check_crate       every rule over one crate, as its config says
//! check_coverage    every crate is declared, and every declaration names a crate
//! check_workspace   both, over a whole repository
//! ```

mod check_coverage;
mod check_crate;
mod check_workspace;

pub use check_coverage::check_coverage;
pub use check_crate::check_crate;
pub use check_workspace::check_workspace;
