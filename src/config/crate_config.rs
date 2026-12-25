// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `CrateConfig`: what `arch.toml` says of one crate.
//!
//! `tests`: where its unit tests live.
//!
//! `layers`: every layer of its `src/` and its rank: a top-level module, or `group/layer`
//! when the crate groups its layers in folders.
//!
//! `untested`: source paths (a prefix inside the crate) that need no unit test.
//!
//! `generated`: paths (a prefix inside the crate) a tool writes, left out of every rule.
//!
//! `allow_unsafe`: its root need not forbid `unsafe`.

use std::collections::BTreeMap;

use super::TestStyle;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrateConfig {
	pub tests: TestStyle,
	pub layers: BTreeMap<String, u8>,
	pub untested: Vec<String>,
	pub generated: Vec<String>,
	pub allow_unsafe: bool,
}
