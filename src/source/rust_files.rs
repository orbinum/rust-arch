// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `rust_files`: every `.rs` file under `dir`, recursively, sorted; nothing when `dir`
//! does not exist. A folder that cannot be read is an error naming it. A link to a folder
//! is followed, as the compiler does, unless it leads back to one that holds it.
//!
//! `walk`: adds to `found` the files under `dir`; `above` are the folders that hold it.

use std::{
	fs, io,
	path::{Path, PathBuf},
};

pub fn rust_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
	let mut found = Vec::new();
	if dir.is_dir() {
		walk(dir, &mut Vec::new(), &mut found)?;
	}
	found.sort();
	Ok(found)
}

fn walk(dir: &Path, above: &mut Vec<PathBuf>, found: &mut Vec<PathBuf>) -> io::Result<()> {
	let named =
		|error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
	let real = fs::canonicalize(dir).map_err(named)?;
	if above.contains(&real) {
		return Ok(());
	}
	above.push(real);
	for entry in fs::read_dir(dir).map_err(named)? {
		let path = entry.map_err(named)?.path();
		if path.is_dir() {
			walk(&path, above, found)?;
		} else if path.extension().is_some_and(|ext| ext == "rs") {
			found.push(path);
		}
	}
	above.pop();
	Ok(())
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

	#[cfg(unix)]
	#[test]
	fn follows_a_linked_folder_but_not_a_cycle() {
		let root = temp_tree("rust-files-links", &[("src/a.rs", ""), ("shared/b.rs", "")]);
		std::os::unix::fs::symlink(root.join("src"), root.join("src/again")).unwrap();
		std::os::unix::fs::symlink(root.join("shared"), root.join("src/shared")).unwrap();
		let src = root.join("src");
		assert_eq!(
			rust_files(&src).unwrap(),
			[src.join("a.rs"), src.join("shared/b.rs")]
		);
	}

	#[test]
	fn nothing_for_a_missing_directory() {
		assert!(rust_files(std::path::Path::new("/no/such/dir"))
			.unwrap()
			.is_empty());
	}
}
