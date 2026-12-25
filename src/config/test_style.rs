// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `TestStyle`: where a crate keeps its unit tests.
//!
//! `Inline`: inside the file they test, in its `#[cfg(test)] mod tests`.
//!
//! `Mirror`: in `tests/unit/`, a file per source file, at the same path.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TestStyle {
	#[default]
	Inline,
	Mirror,
}
