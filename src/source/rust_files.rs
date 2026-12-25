// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `rust_files`: every `.rs` file under `dir`, recursively, sorted; nothing when `dir`
//! does not exist. A folder that cannot be read is an error naming it.

use std::{
	fs, io,
	path::{Path, PathBuf},
};

pub fn rust_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
	let mut found = Vec::new();
	if !dir.is_dir() {
		return Ok(found);
	}
	let named =
		|error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
	for entry in fs::read_dir(dir).map_err(named)? {
		let path = entry.map_err(named)?.path();
		if path.is_dir() {
			found.extend(rust_files(&path)?);
		} else if path.extension().is_some_and(|ext| ext == "rs") {
			found.push(path);
		}
	}
	found.sort();
	Ok(found)
}

#[cfg(test)]
mod tests {
	use super::rust_files;
	use crate::testing::temp_tree;

	#[test]
	fn finds_nested_rust_files_sorted() {
		let root = temp_tree(
			"rust-files",
			&[("b.rs", ""), ("a/c.rs", ""), ("a/notes.md", "")],
		);
		let names: Vec<String> = rust_files(&root)
			.unwrap()
			.iter()
			.map(|path| {
				path.strip_prefix(&root)
					.unwrap()
					.to_string_lossy()
					.replace('\\', "/")
			})
			.collect();
		assert_eq!(names, ["a/c.rs", "b.rs"]);
	}

	#[test]
	fn nothing_for_a_missing_directory() {
		assert!(rust_files(std::path::Path::new("/no/such/dir"))
			.unwrap()
			.is_empty());
	}
}
