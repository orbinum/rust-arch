// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `crate_paths`: every crate of the repository at `root`, by its path from the root with
//! `/` separators (`runtime`, `frame/evm`; `.` for a crate at the root itself), sorted. A
//! crate is a folder whose `Cargo.toml` has a `[package]` table, so a workspace's virtual
//! manifest is none. Hidden folders, `target` and `node_modules` are not entered, and
//! symbolic links are not followed.

use std::{fs, io, path::Path};

const SKIPPED: &[&str] = &["target", "node_modules"];

pub fn crate_paths(root: &Path) -> io::Result<Vec<String>> {
	let mut found = Vec::new();
	walk(root, "", &mut found)?;
	found.sort();
	Ok(found)
}

fn walk(dir: &Path, rel: &str, found: &mut Vec<String>) -> io::Result<()> {
	let named =
		|error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
	let manifest = dir.join("Cargo.toml");
	if manifest.is_file() {
		let text = fs::read_to_string(&manifest).map_err(named)?;
		if text
			.lines()
			.any(|line| line.trim_start().starts_with("[package]"))
		{
			found.push(if rel.is_empty() {
				".".into()
			} else {
				rel.into()
			});
		}
	}
	for entry in fs::read_dir(dir).map_err(named)? {
		let entry = entry.map_err(named)?;
		let name = entry.file_name().to_string_lossy().into_owned();
		let is_folder = entry.file_type().map_err(named)?.is_dir();
		if !is_folder || name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
			continue;
		}
		let inner = if rel.is_empty() {
			name
		} else {
			format!("{rel}/{name}")
		};
		walk(&entry.path(), &inner, found)?;
	}
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::crate_paths;
	use crate::testing::temp_tree;

	#[test]
	fn lists_the_folders_with_a_package_at_any_depth() {
		let root = temp_tree(
			"crate-paths",
			&[
				("Cargo.toml", "[workspace]"),
				("runtime/Cargo.toml", "[package]"),
				("frame/evm/Cargo.toml", "[package]"),
				("frame/evm/precompile/simple/Cargo.toml", "[package]"),
				("docs/readme.md", ""),
				("target/package/x/Cargo.toml", "[package]"),
				("web/node_modules/x/Cargo.toml", "[package]"),
				(".cache/x/Cargo.toml", "[package]"),
			],
		);
		assert_eq!(
			crate_paths(&root).unwrap(),
			["frame/evm", "frame/evm/precompile/simple", "runtime"]
		);
	}

	#[test]
	fn a_package_at_the_root_is_a_dot() {
		let root = temp_tree("crate-paths-root", &[("Cargo.toml", "[package]")]);
		assert_eq!(crate_paths(&root).unwrap(), ["."]);
	}
}
