// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `check_crate`: the violations of the crate at `root/name`, as `config` describes it:
//! `header`, `comments` and `barrels` over its sources, tests and examples; `responsibility`
//! and `layers` over its sources; `inline_tests` or `mirror`, as its test style asks;
//! `forbid_unsafe` on its roots (`lib.rs` and `main.rs`) unless it allows `unsafe`;
//! `test_layout` over its tests. Paths it marks `generated` are left out of every rule, but a
//! unit test may mirror one. Each violation names its file from the repository's root; a
//! file that cannot be read is an error.

use std::{io, path::Path};

use crate::{
	config::{CrateConfig, TestStyle},
	rules::{
		barrels, comments, forbid_unsafe, header, inline_tests, layers, mirror, responsibility,
		test_layout, Violation,
	},
	source::{rust_files, RustFile},
};

pub fn check_crate(root: &Path, name: &str, config: &CrateConfig) -> io::Result<Vec<Violation>> {
	let crate_dir = root.join(name);
	let is_generated = |rel: &str| {
		config
			.generated
			.iter()
			.any(|prefix| rel.starts_with(prefix))
	};
	let load = |folder: &str| -> io::Result<(Vec<RustFile>, Vec<RustFile>)> {
		let files: Vec<RustFile> = rust_files(&crate_dir.join(folder))?
			.iter()
			.map(|path| RustFile::load(&crate_dir, path))
			.collect::<io::Result<_>>()?;
		Ok(files.into_iter().partition(|file| !is_generated(&file.rel)))
	};
	let (src, generated_src) = load("src")?;
	let (tests, generated_tests) = load("tests")?;
	let (examples, _) = load("examples")?;

	let mut found = Vec::new();
	for file in src.iter().chain(&tests).chain(&examples) {
		found.extend(header(file));
		found.extend(comments(file));
		found.extend(barrels(file));
	}
	for file in &src {
		found.extend(responsibility(file));
		found.extend(layers(file, &config.layers));
	}
	match config.tests {
		TestStyle::Inline => {
			for file in &src {
				found.extend(inline_tests(file, &config.untested));
			}
		}
		TestStyle::Mirror => {
			let all_src = [src.clone(), generated_src].concat();
			let all_tests = [tests.clone(), generated_tests].concat();
			let mirrored = mirror(&all_src, &all_tests, &config.untested);
			found.extend(mirrored.into_iter().filter(|v| !is_generated(&v.file)));
		}
	}
	if !config.allow_unsafe {
		for root_file in src
			.iter()
			.filter(|file| ["src/lib.rs", "src/main.rs"].contains(&file.rel.as_str()))
		{
			found.extend(forbid_unsafe(root_file));
		}
	}
	found.extend(test_layout(&tests, config.tests));
	if name != "." {
		for violation in &mut found {
			violation.file = format!("{name}/{}", violation.file);
		}
	}
	Ok(found)
}

#[cfg(test)]
mod tests {
	use super::check_crate;
	use crate::{
		config::{parse_config, CrateConfig},
		testing::{temp_tree, SL},
	};

	fn config(more: &str) -> CrateConfig {
		let text = format!("[crates.k]\nlayers = {{ limits = 1, check = 2 }}\n{more}");
		parse_config(&text).unwrap().crates["k"].clone()
	}

	fn clean() -> Vec<(&'static str, String)> {
		vec![
			(
				"k/src/lib.rs",
				format!("{SL}! k\n#![forbid(unsafe_code)]\npub mod check;\npub mod limits;"),
			),
			(
				"k/src/limits.rs",
				format!("{SL}! p\npub const LIMIT: u8 = 1;"),
			),
			(
				"k/src/check/mod.rs",
				format!("{SL}! c\nmod limit;\npub use limit::limit;"),
			),
			(
				"k/src/check/limit.rs",
				format!("{SL}! l\nuse crate::limits::LIMIT;\npub fn limit() -> u8 {{ LIMIT }}\n#[cfg(test)]\nmod tests {{\n}}"),
			),
			("k/tests/e2e/main.rs", format!("{SL}! e")),
		]
	}

	fn violations(
		label: &str,
		files: &[(&str, String)],
		config: &CrateConfig,
	) -> Vec<(String, &'static str)> {
		let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
		check_crate(&temp_tree(label, &refs), "k", config)
			.unwrap()
			.into_iter()
			.map(|violation| (violation.file, violation.rule))
			.collect()
	}

	fn rules(label: &str, files: &[(&str, String)], config: &CrateConfig) -> Vec<&'static str> {
		let mut rules: Vec<&'static str> = violations(label, files, config)
			.into_iter()
			.map(|(_, rule)| rule)
			.collect();
		rules.sort_unstable();
		rules.dedup();
		rules
	}

	#[test]
	fn a_clean_crate_has_no_violation() {
		assert!(rules("crate-clean", &clean(), &config("")).is_empty());
	}

	#[test]
	fn every_rule_reports_its_own_break() {
		let mut files = clean();
		files[0].1 = format!("{SL}! k\npub mod check;\npub mod limits;");
		files[1].1 = format!("use crate::check::limit;\npub const LIMIT: u8 = 1; {SL} one");
		files[2].1 += "\nfn extra() {}";
		files[3].1 = format!("{SL}! l\npub fn limit() {{}}\npub fn two() {{}}");
		files.push(("k/tests/loose.rs", format!("{SL}! l")));
		assert_eq!(
			rules("crate-broken", &files, &config("")),
			[
				"barrels",
				"comments",
				"forbid_unsafe",
				"header",
				"inline_tests",
				"layers",
				"responsibility",
				"test_layout"
			]
		);
	}

	#[test]
	fn the_test_style_picks_the_rule() {
		let found = violations("crate-mirror", &clean(), &config("tests = \"mirror\""));
		assert_eq!(
			found,
			[
				("k/src/check/limit.rs".to_string(), "mirror"),
				("k/tests/unit/main.rs".to_string(), "test_layout"),
			]
		);
	}

	#[test]
	fn its_exceptions_are_left_out() {
		let mut files = clean();
		files[0].1 = format!("{SL}! k\npub mod check;\npub mod limits;");
		files[3].1 = format!("{SL}! l\npub fn limit() {{}}");
		files.push(("k/src/weights/a.rs", "fn a() {}".to_string()));
		let more =
			"allow-unsafe = true\nuntested = [\"src/check/\"]\ngenerated = [\"src/weights/\"]";
		assert!(rules("crate-exceptions", &files, &config(more)).is_empty());
		assert_eq!(
			rules("crate-no-exceptions", &files, &config("")),
			["forbid_unsafe", "header", "inline_tests", "layers"]
		);
	}

	#[test]
	fn a_unit_test_may_mirror_a_generated_source() {
		let mut files = clean();
		for path in [
			"k/tests/unit/main.rs",
			"k/tests/unit/check/limit.rs",
			"k/tests/unit/weights.rs",
		] {
			files.push((path, format!("{SL}! t")));
		}
		files.push(("k/src/weights.rs", "fn a() {}".to_string()));
		let more = "tests = \"mirror\"\ngenerated = [\"src/weights.rs\"]";
		assert!(rules("crate-mirror-generated", &files, &config(more)).is_empty());
	}

	#[test]
	fn both_roots_forbid_unsafe() {
		let mut files = clean();
		files.push(("k/src/main.rs", format!("{SL}! m\nfn main() {{}}")));
		assert_eq!(
			violations("crate-two-roots", &files, &config("")),
			[("k/src/main.rs".to_string(), "forbid_unsafe")]
		);
	}

	#[test]
	fn examples_answer_to_the_header() {
		let mut files = clean();
		files.push(("k/examples/run.rs", "fn main() {}".to_string()));
		assert_eq!(
			violations("crate-examples", &files, &config("")),
			[("k/examples/run.rs".to_string(), "header")]
		);
	}

	#[test]
	fn a_file_it_cannot_read_is_an_error() {
		let root = temp_tree("crate-unreadable", &[("k/src/lib.rs", "")]);
		std::fs::write(root.join("k/src/bad.rs"), [0xff, 0xfe]).unwrap();
		let error = check_crate(&root, "k", &config("")).unwrap_err();
		assert!(error.to_string().contains("bad.rs"), "{error}");
	}
}
