// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `test_layout`: where a crate's `tests/` keeps its files, by its test style. Both have one
//! e2e binary, `tests/e2e/main.rs`, and shared fixtures in `tests/support/`. `Mirror` adds
//! the unit tests' binary, `tests/unit/main.rs`, and asks for both; `Inline` keeps unit tests
//! in the files they test, so a crate may have no `tests/` at all.

use super::Violation;
use crate::{config::TestStyle, source::RustFile};

pub fn test_layout(tests: &[RustFile], style: TestStyle) -> Vec<Violation> {
	let folders: &[&str] = match style {
		TestStyle::Inline if tests.is_empty() => return Vec::new(),
		TestStyle::Inline => &["e2e"],
		TestStyle::Mirror => &["unit", "e2e"],
	};
	let mut found: Vec<Violation> = folders
		.iter()
		.map(|folder| format!("tests/{folder}/main.rs"))
		.filter(|binary| !tests.iter().any(|file| file.rel == *binary))
		.map(|binary| Violation::new(&binary, 0, "test_layout", "the test binary is missing"))
		.collect();
	let allowed: Vec<String> = folders
		.iter()
		.chain(&["support"])
		.map(|folder| format!("tests/{folder}/"))
		.collect();
	found.extend(
		tests
			.iter()
			.filter(|file| !allowed.iter().any(|folder| file.rel.starts_with(folder)))
			.map(|file| {
				Violation::new(
					&file.rel,
					0,
					"test_layout",
					format!("a test outside {}", allowed.join(", ")),
				)
			}),
	);
	found
}

#[cfg(test)]
mod tests {
	use super::test_layout;
	use crate::{config::TestStyle, source::RustFile};

	fn flagged(paths: &[&str], style: TestStyle) -> Vec<String> {
		let files: Vec<RustFile> = paths.iter().map(|p| RustFile::from_source(p, "")).collect();
		test_layout(&files, style)
			.into_iter()
			.map(|violation| violation.file)
			.collect()
	}

	#[test]
	fn inline_asks_for_nothing_or_for_the_e2e_binary() {
		let whole = [
			"tests/e2e/main.rs",
			"tests/e2e/flow.rs",
			"tests/support/mod.rs",
		];
		assert!(flagged(&[], TestStyle::Inline).is_empty());
		assert!(flagged(&whole, TestStyle::Inline).is_empty());
		assert_eq!(
			flagged(&["tests/unit/main.rs"], TestStyle::Inline),
			["tests/e2e/main.rs", "tests/unit/main.rs"]
		);
	}

	#[test]
	fn mirror_asks_for_both_binaries() {
		let whole = [
			"tests/unit/main.rs",
			"tests/unit/a/b.rs",
			"tests/e2e/main.rs",
		];
		assert!(flagged(&whole, TestStyle::Mirror).is_empty());
		assert_eq!(
			flagged(&["tests/unit/main.rs", "tests/loose.rs"], TestStyle::Mirror),
			["tests/e2e/main.rs", "tests/loose.rs"]
		);
	}
}
