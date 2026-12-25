// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `check_coverage`: a violation for each crate of the repository (`paths`) that `config`
//! neither checks nor ignores, so a new crate cannot skip the rules unnoticed; and for each
//! entry of `config` that names no crate, so the file does not outlive what it describes.
//! A crate `config` lists is checked even where an `ignore` pattern matches it.

use crate::{
	config::{matches_path, ArchConfig},
	rules::Violation,
};

pub fn check_coverage(paths: &[String], config: &ArchConfig) -> Vec<Violation> {
	let undeclared = paths
		.iter()
		.filter(|path| !config.crates.contains_key(*path))
		.filter(|path| {
			!config
				.ignore
				.iter()
				.any(|pattern| matches_path(pattern, path))
		})
		.map(|path| format!("crate `{path}` is not declared: add it to `crates` or to `ignore`"));
	let gone = config
		.crates
		.keys()
		.filter(|name| !paths.contains(name))
		.map(|name| format!("`crates.\"{name}\"` names no crate"));
	let idle = config
		.ignore
		.iter()
		.filter(|pattern| !paths.iter().any(|path| matches_path(pattern, path)))
		.map(|pattern| format!("`ignore` pattern `{pattern}` matches no crate"));
	undeclared
		.chain(gone)
		.chain(idle)
		.map(|message| Violation::new("arch.toml", 0, "coverage", message))
		.collect()
}

#[cfg(test)]
mod tests {
	use super::check_coverage;
	use crate::config::parse_config;

	fn messages(paths: &[&str], text: &str) -> Vec<String> {
		let paths: Vec<String> = paths.iter().map(ToString::to_string).collect();
		check_coverage(&paths, &parse_config(text).unwrap())
			.into_iter()
			.map(|violation| violation.message)
			.collect()
	}

	#[test]
	fn passes_when_every_crate_is_declared() {
		let text = "ignore = [\"client/*\"]\n[crates.runtime]\n[crates.\"client/own\"]";
		assert!(messages(&["client/db", "client/own", "runtime"], text).is_empty());
	}

	#[test]
	fn a_star_does_not_cover_the_crate_at_the_root() {
		for pattern in ["*", "*/**"] {
			let found = messages(&[".", "a"], &format!("ignore = [\"{pattern}\"]"));
			assert_eq!(found.len(), 1, "{pattern}");
			assert!(found[0].contains("`.` is not declared"), "{}", found[0]);
		}
		for pattern in [".", "**"] {
			let found = messages(&["."], &format!("ignore = [\"{pattern}\"]"));
			assert!(found.is_empty(), "{pattern}");
		}
	}

	#[test]
	fn flags_an_undeclared_crate_and_entries_that_name_none() {
		let found = messages(&["new"], "ignore = [\"old/*\"]\n[crates.gone]");
		assert_eq!(found.len(), 3);
		assert!(found[0].contains("`new` is not declared"));
		assert!(found[1].contains("\"gone\"` names no crate"));
		assert!(found[2].contains("`old/*` matches no crate"));
	}
}
