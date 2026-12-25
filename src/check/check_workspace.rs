// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `check_workspace`: the violations of the repository at `root`: those of its declarations
//! (`check_coverage`), then those of each crate `config` lists (`check_crate`), in path
//! order. A crate that does not exist is reported once, by its declaration.

use std::{io, path::Path};

use super::{check_coverage, check_crate};
use crate::{config::ArchConfig, rules::Violation, source::crate_paths};

pub fn check_workspace(root: &Path, config: &ArchConfig) -> io::Result<Vec<Violation>> {
	let paths = crate_paths(root)?;
	let mut found = check_coverage(&paths, config);
	for (name, crate_config) in &config.crates {
		if paths.contains(name) {
			found.extend(check_crate(root, name, crate_config)?);
		}
	}
	Ok(found)
}

#[cfg(test)]
mod tests {
	use super::check_workspace;
	use crate::{config::parse_config, testing::temp_tree};

	#[test]
	fn reports_declarations_first_and_leaves_ignored_crates_alone() {
		let root = temp_tree(
			"check-workspace",
			&[
				("own/Cargo.toml", "[package]"),
				("own/src/lib.rs", "#![forbid(unsafe_code)]"),
				("vendor/a/Cargo.toml", "[package]"),
				("vendor/a/src/lib.rs", "fn a() {}"),
				("new/Cargo.toml", "[package]"),
			],
		);
		let config = parse_config("ignore = [\"vendor/*\"]\n[crates.own]\n[crates.gone]").unwrap();
		let found: Vec<(String, &str)> = check_workspace(&root, &config)
			.unwrap()
			.into_iter()
			.map(|violation| (violation.file, violation.rule))
			.collect();
		assert_eq!(
			found,
			[
				("arch.toml".to_string(), "coverage"),
				("arch.toml".to_string(), "coverage"),
				("own/src/lib.rs".to_string(), "header"),
			]
		);
	}
}
