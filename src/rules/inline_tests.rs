// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `inline_tests`: a source file with behaviour (a `fn` with a body before its tests) ends
//! with its unit tests, a `#[cfg(test)]` module named `tests`, which tests that file:
//! code after that module is a violation.
//! Barrels, files without behaviour (types, constant tables, a trait's signatures) and
//! paths starting with one of `untested` need none. A `tests` module must not live in a
//! file of its own (`mod tests;`): the tests sit in the file they test.

use super::Violation;
use crate::source::{has_behaviour, tests_end, tests_start, RustFile};

pub fn inline_tests(file: &RustFile, untested: &[String]) -> Vec<Violation> {
	if !file.rel.starts_with("src/") || untested.iter().any(|prefix| file.rel.starts_with(prefix)) {
		return Vec::new();
	}
	let body = file.code();
	if let Some((number, _)) = body.iter().find(|(_, code)| code.trim() == "mod tests;") {
		return vec![Violation::new(
			&file.rel,
			*number,
			"inline_tests",
			"`mod tests;` in a file of its own: write the tests inside the file they test",
		)];
	}
	if file.is_barrel() {
		return Vec::new();
	}
	if let Some(start) = tests_start(&body) {
		return body[tests_end(&body, start)..]
			.iter()
			.find(|(_, code)| !code.trim().is_empty())
			.map(|(number, _)| {
				Violation::new(
					&file.rel,
					*number,
					"inline_tests",
					"code after the tests: `mod tests` ends the file",
				)
			})
			.into_iter()
			.collect();
	}
	if !has_behaviour(&body) {
		return Vec::new();
	}
	vec![Violation::new(
		&file.rel,
		0,
		"inline_tests",
		"has behaviour and no `#[cfg(test)] mod tests { … }`",
	)]
}

#[cfg(test)]
mod tests {
	use super::inline_tests;
	use crate::{source::RustFile, testing::SL};

	fn check(rel: &str, body: &str, untested: &[&str]) -> usize {
		let untested: Vec<String> = untested.iter().map(ToString::to_string).collect();
		inline_tests(
			&RustFile::from_source(rel, &format!("{SL}! a\n{body}")),
			&untested,
		)
		.len()
	}

	#[test]
	fn passes_behaviour_with_its_tests() {
		let body = "pub fn a() {}\n#[cfg(test)]\nmod tests {\n\t#[test]\n\tfn a() {}\n}";
		assert_eq!(check("src/x/a.rs", body, &[]), 0);
	}

	#[test]
	fn passes_tests_with_attributes_of_their_own() {
		let body = "pub fn a() {}\n#[cfg(test)]\n#[allow(dead_code)]\nmod tests {\n}\n";
		assert_eq!(check("src/x/a.rs", body, &[]), 0);
	}

	#[test]
	fn flags_code_after_the_tests() {
		let body = "pub fn a() {}\n#[cfg(test)]\nmod tests {\n}\n\nfn b() {}\nfn c() {}";
		assert_eq!(check("src/x/a.rs", body, &[]), 1);
	}

	#[test]
	fn flags_behaviour_without_tests() {
		assert_eq!(check("src/x/a.rs", "pub fn a() {}", &[]), 1);
	}

	#[test]
	fn passes_a_trait_of_signatures() {
		let body = "pub trait A {\n\tfn a(x: u8)\n\t\t-> bool;\n\tfn b();\n}";
		assert_eq!(check("src/x/a.rs", body, &[]), 0);
	}

	#[test]
	fn reads_a_semicolon_inside_the_signature_as_part_of_it() {
		assert_eq!(
			check("src/x/a.rs", "pub fn a(x: [u8; 4]) -> u8 {\n\tx[0]\n}", &[]),
			1
		);
	}

	#[test]
	fn flags_a_trait_with_a_provided_method() {
		let body = "pub trait A {\n\tfn a() -> bool {\n\t\ttrue\n\t}\n}";
		assert_eq!(check("src/x/a.rs", body, &[]), 1);
	}

	#[test]
	fn passes_files_without_behaviour() {
		assert_eq!(
			check("src/x/a.rs", "pub struct A;\npub const B: u8 = 1;", &[]),
			0
		);
	}

	#[test]
	fn flags_tests_in_a_file_of_their_own() {
		assert_eq!(
			check("src/x/mod.rs", "mod a;\n#[cfg(test)]\nmod tests;", &[]),
			1
		);
	}

	#[test]
	fn skips_barrels_exemptions_and_files_outside_src() {
		assert_eq!(check("src/x/mod.rs", "mod a;", &[]), 0);
		assert_eq!(check("src/gen/a.rs", "pub fn a() {}", &["src/gen/"]), 0);
		assert_eq!(check("tests/e2e/a.rs", "fn a() {}", &[]), 0);
	}
}
