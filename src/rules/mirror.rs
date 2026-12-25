// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `mirror`: `tests/unit/<path>.rs` tests `src/<path>.rs`. Among a crate's `tests`, a unit
//! test whose source file does not exist is a violation, and so is a source file with
//! behaviour and no unit test, unless its path starts with one of `untested`. Barrels on
//! either side are skipped.

use super::Violation;
use crate::source::{has_behaviour, RustFile};

pub fn mirror(src: &[RustFile], tests: &[RustFile], untested: &[String]) -> Vec<Violation> {
	let mut found = Vec::new();
	for test in tests.iter().filter(|file| !file.is_barrel()) {
		let Some(path) = test.rel.strip_prefix("tests/unit/") else {
			continue;
		};
		let source = format!("src/{path}");
		if !src.iter().any(|file| file.rel == source) {
			found.push(Violation::new(
				&test.rel,
				0,
				"mirror",
				format!("tests `{source}`, which does not exist"),
			));
		}
	}
	for file in src.iter().filter(|file| !file.is_barrel()) {
		let exempt = untested.iter().any(|prefix| file.rel.starts_with(prefix));
		if exempt || !has_behaviour(&file.code()) {
			continue;
		}
		let Some(path) = file.rel.strip_prefix("src/") else {
			continue;
		};
		let test = format!("tests/unit/{path}");
		if !tests.iter().any(|candidate| candidate.rel == test) {
			found.push(Violation::new(
				&file.rel,
				0,
				"mirror",
				format!("has behaviour and no unit test: `{test}`"),
			));
		}
	}
	found
}

#[cfg(test)]
mod tests {
	use super::mirror;
	use crate::source::RustFile;

	fn file(rel: &str, body: &str) -> RustFile {
		RustFile::from_source(rel, body)
	}

	#[test]
	fn passes_a_mirrored_crate() {
		let src = [
			file("src/lib.rs", "pub mod a;"),
			file("src/a/b.rs", "pub fn b() {}"),
			file("src/a/table.rs", "pub const X: u8 = 1;"),
		];
		let tests = [
			file("tests/unit/main.rs", "mod a;"),
			file("tests/unit/a/b.rs", ""),
			file("tests/e2e/flow.rs", ""),
		];
		assert!(mirror(&src, &tests, &[]).is_empty());
	}

	#[test]
	fn flags_an_orphan_test_and_an_untested_file() {
		let src = [file("src/a/b.rs", "pub fn b() {}")];
		let tests = [file("tests/unit/a/gone.rs", "")];
		let files: Vec<String> = mirror(&src, &tests, &[])
			.into_iter()
			.map(|violation| violation.file)
			.collect();
		assert_eq!(files, ["tests/unit/a/gone.rs", "src/a/b.rs"]);
	}

	#[test]
	fn passes_an_untested_path() {
		let src = [file("src/bindings/keys.rs", "pub fn keys() {}")];
		assert!(mirror(&src, &[], &["src/bindings/".to_string()]).is_empty());
	}
}
