// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `forbid_unsafe`: a crate root (`lib.rs` or a binary's `main.rs`) forbids `unsafe` with
//! `#![forbid(unsafe_code)]`, alone or among other lints.

use super::Violation;
use crate::source::RustFile;

pub fn forbid_unsafe(root: &RustFile) -> Vec<Violation> {
	let code = root.code();
	let forbids = |at: usize| {
		let text: String = code[at..].iter().map(|(_, line)| line.as_str()).collect();
		text.trim_start()
			.strip_prefix("#![forbid(")
			.and_then(|lints| lints.split(')').next())
			.is_some_and(|lints| lints.split(',').any(|lint| lint.trim() == "unsafe_code"))
	};
	if (0..code.len()).any(|at| code[at].1.contains("forbid(") && forbids(at)) {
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
	fn reads_unsafe_code_among_other_lints() {
		for (attribute, found) in [
			("#![forbid(unsafe_code, unused)]", 0),
			("#![forbid(\n\tunused,\n\tunsafe_code,\n)]", 0),
			("#![forbid(unused)]", 1),
			("#![deny(unsafe_code)]", 1),
		] {
			let root = RustFile::from_source("src/lib.rs", &format!("{SL}! a\n{attribute}"));
			assert_eq!(forbid_unsafe(&root).len(), found, "{attribute}");
		}
	}

	#[test]
	fn flags_a_root_that_does_not() {
		let root = RustFile::from_source("src/main.rs", &format!("{SL}! a\nmod cli;"));
		assert_eq!(forbid_unsafe(&root).len(), 1);
	}
}
