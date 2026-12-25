// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `forbid_unsafe`: the crate root (`lib.rs` or a binary's `main.rs`) forbids `unsafe`
//! with `#![forbid(unsafe_code)]`.

use super::Violation;
use crate::source::RustFile;

pub fn forbid_unsafe(root: &RustFile) -> Vec<Violation> {
	if root
		.lines
		.iter()
		.any(|line| line.trim() == "#![forbid(unsafe_code)]")
	{
		return Vec::new();
	}
	vec![Violation::new(
		&root.rel,
		0,
		"forbid_unsafe",
		"the crate root does not forbid `unsafe` (`#![forbid(unsafe_code)]`)",
	)]
}

#[cfg(test)]
mod tests {
	use super::forbid_unsafe;
	use crate::{source::RustFile, testing::SL};

	#[test]
	fn passes_a_root_that_forbids_unsafe() {
		let root =
			RustFile::from_source("src/lib.rs", &format!("{SL}! a\n#![forbid(unsafe_code)]"));
		assert!(forbid_unsafe(&root).is_empty());
	}

	#[test]
	fn flags_a_root_that_does_not() {
		let root = RustFile::from_source("src/main.rs", &format!("{SL}! a\nmod cli;"));
		assert_eq!(forbid_unsafe(&root).len(), 1);
	}
}
