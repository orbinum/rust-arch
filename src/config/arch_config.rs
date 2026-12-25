// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `ArchConfig`: a repository's `arch.toml`, its presets already applied.
//!
//! `ignore`: patterns of the crates the rules leave alone (`matches_path`).
//!
//! `crates`: the crates the rules check, by their path from the root.

use std::collections::BTreeMap;

use super::CrateConfig;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchConfig {
	pub ignore: Vec<String>,
	pub crates: BTreeMap<String, CrateConfig>,
}
