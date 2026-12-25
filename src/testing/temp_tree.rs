// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `temp_tree`: a fresh directory under the system's temporary one, named by `label` and
//! the process, holding `files` (path relative to it, contents). An existing one of the
//! same name is replaced.

use std::path::PathBuf;

pub fn temp_tree(label: &str, files: &[(&str, &str)]) -> PathBuf {
	let root = std::env::temp_dir().join(format!("orbinum-arch-{label}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	std::fs::create_dir_all(&root).expect("mkdir");
	for (path, contents) in files {
		let full = root.join(path);
		std::fs::create_dir_all(full.parent().expect("a file has a parent")).expect("mkdir");
		std::fs::write(full, contents).expect("write");
	}
	root
}

#[cfg(test)]
mod tests {
	use super::temp_tree;

	#[test]
	fn holds_its_files_and_replaces_an_old_tree() {
		let old = temp_tree("temp-tree", &[("old.txt", "x")]);
		let root = temp_tree("temp-tree", &[("a/b.txt", "y")]);
		assert_eq!(old, root);
		assert!(!root.join("old.txt").exists());
		assert_eq!(std::fs::read_to_string(root.join("a/b.txt")).unwrap(), "y");
	}
}
