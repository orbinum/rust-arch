// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `layers`: a source file of layer `L` (the first segment of its path under `src/`, or
//! the first two when the layers are grouped in folders: `foundation/primitives`)
//! names only layers ranked below `L` (or `L` itself), and always by the layer:
//! `crate::digest::Digest`, never `crate::Digest` nor `crate::*`, which read the crate
//! root's re-exports, the consumers' door; nor `crate::foundation::X`, a group's barrel.
//! A path through `super::` is read as the `crate::` one it stands for. `ranks` is the
//! crate's `layers` in `arch.toml`; a layer missing from it is a violation. The crate root
//! (`lib.rs`, `main.rs`) is not checked, nor a group's barrel (`foundation/mod.rs`, when
//! `ranks` holds a `foundation/…`). A macro called at the root (`crate::ensure!`) passes:
//! `#[macro_export]` puts it nowhere else. The file's unit tests (`#[cfg(test)] mod tests
//! { … }`) run in the assembled crate, so they may name any layer, `test_utils` included;
//! still by the layer, never the crate root.
//!
//! `module_of`: the module the file at `path`, under `src/`, holds.

use std::collections::BTreeMap;

use super::Violation;
use crate::source::{named_paths, tests_end, tests_start, RustFile};

pub fn layers(file: &RustFile, ranks: &BTreeMap<String, u8>) -> Vec<Violation> {
	let Some(path) = file.rel.strip_prefix("src/") else {
		return Vec::new();
	};
	if path == "lib.rs" || path == "main.rs" {
		return Vec::new();
	}
	let is_group = |name: &str| {
		!ranks.contains_key(name) && ranks.keys().any(|key| key.split('/').next() == Some(name))
	};
	let layer_of = |module: &[String]| match module {
		[first, second, ..] if is_group(first) => format!("{first}/{second}"),
		[first, ..] => first.clone(),
		[] => String::new(),
	};
	let module = module_of(path);
	if path.ends_with("/mod.rs") && module.len() == 1 && is_group(&module[0]) {
		return Vec::new();
	}
	let layer = layer_of(&module);
	let Some(own) = ranks.get(&layer).copied() else {
		return vec![Violation::new(
			&file.rel,
			0,
			"layers",
			format!("layer `{layer}` is not ranked in arch.toml"),
		)];
	};
	let code = file.code();
	let start = tests_start(&code).unwrap_or(code.len());
	let end = tests_end(&code, start);
	let mut named: Vec<(usize, String, bool)> = Vec::new();
	for (part, in_tests) in [
		(&code[..start], false),
		(&code[start..end], true),
		(&code[end..], false),
	] {
		for (line, target) in named_paths(part, &module) {
			let root_macro = target.len() == 1 && target[0].ends_with('!');
			let name = (line, layer_of(&target), in_tests);
			if !target.is_empty() && !root_macro && !named.contains(&name) {
				named.push(name);
			}
		}
	}
	named
		.into_iter()
		.filter_map(|(line, name, in_tests)| {
			let written = name.replace('/', "::");
			let message = if name.starts_with(|c: char| c.is_uppercase() || c == '*') {
				format!("`crate::{written}` reads the crate root: import it from its layer")
			} else if name == layer || in_tests {
				return None;
			} else {
				match ranks.get(&name) {
					None => format!("`crate::{written}` is not a layer: import it from its layer"),
					Some(rank) if *rank >= own => format!(
						"layer `{layer}` (rank {own}) imports `{name}` (rank {rank}): only lower layers"
					),
					Some(_) => return None,
				}
			};
			Some(Violation::new(&file.rel, line, "layers", message))
		})
		.collect()
}

fn module_of(path: &str) -> Vec<String> {
	let path = path.trim_end_matches(".rs");
	path.strip_suffix("/mod")
		.unwrap_or(path)
		.split('/')
		.map(ToString::to_string)
		.collect()
}

#[cfg(test)]
mod tests {
	use super::layers;
	use crate::{source::RustFile, testing::SL};

	const RANKS: &[(&str, u8)] = &[("low", 1), ("mid", 2), ("peer", 2), ("high", 3)];

	fn messages(rel: &str, body: &str, ranks: &[(&str, u8)]) -> Vec<String> {
		let ranks = ranks.iter().map(|(n, r)| (n.to_string(), *r)).collect();
		layers(
			&RustFile::from_source(rel, &format!("{SL}! a\n{body}")),
			&ranks,
		)
		.iter()
		.map(|violation| violation.message.clone())
		.collect()
	}

	fn check(rel: &str, body: &str) -> Vec<String> {
		messages(rel, body, RANKS)
	}

	#[test]
	fn passes_lower_layers_and_itself() {
		let body = "use crate::low::Thing;\nuse crate::mid::other;\nfn a() { crate::low::f(); }";
		assert!(check("src/mid/a.rs", body).is_empty());
	}

	#[test]
	fn flags_a_higher_or_equal_layer() {
		assert_eq!(check("src/mid/a.rs", "use crate::high::x;").len(), 1);
		assert_eq!(check("src/mid/a.rs", "use crate::peer::x;").len(), 1);
	}

	#[test]
	fn flags_the_crate_root_and_unranked_names() {
		let found = check("src/mid/a.rs", "use crate::{Thing, helper};");
		assert_eq!(found.len(), 2);
		assert!(found[0].contains("crate root"));
		assert!(found[1].contains("not a layer"));
	}

	#[test]
	fn lets_the_unit_tests_name_any_layer_but_not_the_root() {
		let body = "use crate::low::a;\n#[cfg(test)]\nmod tests {\n\tuse crate::high::x;\n\tuse crate::Thing;\n}";
		let found = check("src/mid/a.rs", body);
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("crate root"));
	}

	#[test]
	fn reads_super_as_the_crate_path_it_stands_for() {
		for (rel, body, found) in [
			("src/mid.rs", "use super::high::x;", 1),
			("src/mid.rs", "use super::low::x;", 0),
			("src/mid.rs", "use super::Thing;", 1),
			("src/mid/mod.rs", "use super::high::x;", 1),
			("src/mid/a.rs", "use super::b::X;", 0),
			("src/mid/a.rs", "use super::super::high::x;", 1),
			("src/mid/a.rs", "mod c {\n\tuse super::super::high;\n}", 0),
		] {
			assert_eq!(check(rel, body).len(), found, "{rel}: {body}");
		}
		let found = check_grouped("src/base/low.rs", "use super::mid::x;");
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("`base/mid`"));
	}

	#[test]
	fn the_unit_tests_reach_their_file_through_super() {
		let body = "#[cfg(test)]\nmod tests {\n\tuse super::*;\n\tuse super::super::high::x;\n}";
		assert!(check("src/mid.rs", body).is_empty());
		let root = "#[cfg(test)]\nmod tests {\n\tuse super::super::Thing;\n}";
		assert_eq!(check("src/mid.rs", root).len(), 1);
	}

	#[test]
	fn code_after_the_unit_tests_is_checked() {
		let body = "#[cfg(test)]\nmod tests {\n}\nuse crate::high::x;";
		assert_eq!(check("src/mid/a.rs", body).len(), 1);
	}

	#[test]
	fn a_glob_of_the_root_reads_it_and_an_exported_macro_does_not() {
		let found = check("src/mid/a.rs", "use crate::*;");
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("crate root"));
		assert!(check("src/mid/a.rs", "fn a() { crate::ensure!(b); }").is_empty());
	}

	#[test]
	fn names_an_unranked_target_as_it_is_written() {
		let found = check("src/mid/a.rs", "use crate::other::Thing;");
		assert!(
			found[0].contains("`crate::other` is not a layer"),
			"{}",
			found[0]
		);
	}

	#[test]
	fn reads_a_raw_name_without_its_prefix() {
		let ranks = [("type", 1), ("high", 2)];
		assert!(messages("src/high.rs", "use crate::r#type::X;", &ranks).is_empty());
	}

	#[test]
	fn reads_groups_across_lines() {
		let body = "use crate::{\n    low::a,\n    high::{b, c},\n};";
		let found = check("src/mid/a.rs", body);
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("`high`"));
	}

	#[test]
	fn a_name_ending_in_crate_is_not_the_root() {
		assert!(check(
			"src/mid/mod.rs",
			"mod check_crate;\npub use check_crate::check_crate;"
		)
		.is_empty());
	}

	#[test]
	fn flags_an_unranked_layer() {
		assert_eq!(check("src/other.rs", "fn a() {}").len(), 1);
	}

	#[test]
	fn flags_an_unranked_layer_written_as_a_folder() {
		let expected = ["layer `other` is not ranked in arch.toml"];
		for rel in ["src/other/mod.rs", "src/other/a.rs"] {
			assert_eq!(check(rel, "mod a;"), expected, "{rel}");
			assert_eq!(check_grouped(rel, "mod a;"), expected, "{rel}");
		}
		assert_eq!(check_grouped("src/bas/mod.rs", "mod a;").len(), 1);
	}

	const GROUPED: &[(&str, u8)] = &[
		("base/low", 1),
		("base/mid", 2),
		("top/high", 3),
		("flat", 1),
	];

	fn check_grouped(rel: &str, body: &str) -> Vec<String> {
		messages(rel, body, GROUPED)
	}

	#[test]
	fn reads_layers_grouped_in_folders() {
		let body =
			"use crate::{base::{low::a, mid::b}, flat::c};\nfn a() { crate::base::low::f(); }";
		assert!(check_grouped("src/base/mid/a.rs", body).is_empty());
		let found = check_grouped("src/base/mid/a.rs", "use crate::top::{high::x};");
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("`top/high`"));
	}

	#[test]
	fn a_group_is_not_a_layer() {
		let found = check_grouped("src/base/mid/a.rs", "use crate::base::Thing;");
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("not a layer"));
		assert_eq!(check_grouped("src/base/other.rs", "fn a() {}").len(), 1);
		assert!(check_grouped("src/base/mod.rs", "pub mod low;").is_empty());
	}

	#[test]
	fn skips_the_roots_and_tests_outside_src() {
		assert!(check("src/lib.rs", "use crate::high::x;").is_empty());
		assert!(check("src/main.rs", "use crate::high::x;").is_empty());
		assert!(check("tests/e2e/a.rs", "use crate::high::x;").is_empty());
	}
}
