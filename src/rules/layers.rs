// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `layers`: a source file of layer `L` (the first segment of its path under `src/`, or
//! the first two when the layers are grouped in folders: `foundation/primitives`)
//! names, through `crate::`, only layers ranked below `L` (or `L` itself), and always
//! by the layer: `crate::digest::Digest`, never `crate::Digest`, which reads the crate
//! root's re-exports, the consumers' door; nor `crate::foundation::X`, a group's
//! barrel. `ranks` is the crate's `layers` in `arch.toml`; a layer missing from it
//! is a violation. The crate root (`lib.rs`, `main.rs`) is not checked, nor a group's
//! barrel (`foundation/mod.rs`, when `ranks` holds a `foundation/…`). Groups
//! (`crate::{a, b::C}`) are read across lines; `crate::` counts only where it starts a
//! word, so `check_crate::run` is not a path from the root. The unit tests that end a
//! file (`#[cfg(test)] mod tests { … }`) run in the assembled crate, so they may name
//! any layer, `test_utils` included; still by the layer, never the crate root.

use std::collections::BTreeMap;

use super::Violation;
use crate::source::{tests_start, RustFile};

pub fn layers(file: &RustFile, ranks: &BTreeMap<String, u8>) -> Vec<Violation> {
	let Some(path) = file.rel.strip_prefix("src/") else {
		return Vec::new();
	};
	if path == "lib.rs" || path == "main.rs" {
		return Vec::new();
	}
	let rank_of = |name: &str| ranks.get(name).copied();
	let mut segments = path
		.split('/')
		.map(|segment| segment.trim_end_matches(".rs"));
	let first = segments.next().unwrap_or(path);
	let is_group = rank_of(first).is_none()
		&& ranks
			.keys()
			.any(|name| name.split('/').next() == Some(first));
	let layer = match segments.next() {
		Some("mod") if is_group => return Vec::new(),
		Some(second) if is_group => format!("{first}/{second}"),
		_ => first.to_string(),
	};
	let layer = layer.as_str();
	let Some(own) = rank_of(layer) else {
		return vec![Violation::new(
			&file.rel,
			0,
			"layers",
			format!("layer `{layer}` is not ranked in arch.toml"),
		)];
	};
	let body = file.code();
	let text: String = body
		.iter()
		.map(|(_, code)| code.as_str())
		.collect::<Vec<_>>()
		.join("\n");
	let line_of = |offset: usize| {
		let newlines = text[..offset].matches('\n').count();
		body.get(newlines).map(|(number, _)| *number).unwrap_or(0)
	};
	let tests_from = tests_start(&body).map_or(text.len(), |index| {
		body[..index].iter().map(|(_, code)| code.len() + 1).sum()
	});
	let mut found = Vec::new();
	for (offset, _) in text.match_indices("crate::") {
		let starts_a_word = text[..offset]
			.chars()
			.next_back()
			.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
		if !starts_a_word {
			continue;
		}
		let start = offset + "crate::".len();
		let mut names: Vec<String> = targets(&text[start..])
			.into_iter()
			.map(|(first, second)| match second {
				Some(second) if rank_of(&first).is_none() => format!("{first}/{second}"),
				_ => first,
			})
			.collect();
		names.dedup();
		for name in names {
			let line = line_of(offset);
			if name.starts_with(|c: char| c.is_uppercase()) {
				found.push(Violation::new(
					&file.rel,
					line,
					"layers",
					format!("`crate::{name}` reads the crate root: import it from its layer"),
				));
				continue;
			}
			if name == layer || offset >= tests_from {
				continue;
			}
			match rank_of(&name) {
				None => found.push(Violation::new(
					&file.rel,
					line,
					"layers",
					format!("`crate::{name}` is not a layer: import it from its layer"),
				)),
				Some(rank) if rank >= own => found.push(Violation::new(
					&file.rel,
					line,
					"layers",
					format!(
						"layer `{layer}` (rank {own}) imports `{name}` (rank {rank}): only lower layers"
					),
				)),
				Some(_) => {}
			}
		}
	}
	found
}

fn targets(after: &str) -> Vec<(String, Option<String>)> {
	match group_body(after) {
		Some(group) => split_top_level(group)
			.into_iter()
			.flat_map(|part| first_two(part.trim()))
			.collect(),
		None => first_two(after),
	}
}

fn first_two(path: &str) -> Vec<(String, Option<String>)> {
	let Some(first) = first_segment(path) else {
		return Vec::new();
	};
	let Some(rest) = path[first.len()..].trim_start().strip_prefix("::") else {
		return vec![(first, None)];
	};
	let rest = rest.trim_start();
	let seconds: Vec<String> = match group_body(rest) {
		Some(group) => split_top_level(group)
			.into_iter()
			.filter_map(|part| first_segment(part.trim()))
			.collect(),
		None => first_segment(rest).into_iter().collect(),
	};
	if seconds.is_empty() {
		return vec![(first, None)];
	}
	seconds
		.into_iter()
		.map(|second| (first.clone(), Some(second)))
		.collect()
}

fn group_body(after: &str) -> Option<&str> {
	let group = after.strip_prefix('{')?;
	let mut depth = 0usize;
	for (i, c) in group.char_indices() {
		match c {
			'{' => depth += 1,
			'}' if depth == 0 => return Some(&group[..i]),
			'}' => depth -= 1,
			_ => {}
		}
	}
	Some(group)
}

fn split_top_level(group: &str) -> Vec<&str> {
	let mut parts = Vec::new();
	let mut depth = 0usize;
	let mut start = 0;
	for (i, c) in group.char_indices() {
		match c {
			'{' => depth += 1,
			'}' => depth = depth.saturating_sub(1),
			',' if depth == 0 => {
				parts.push(&group[start..i]);
				start = i + 1;
			}
			_ => {}
		}
	}
	parts.push(&group[start..]);
	parts
}

fn first_segment(path: &str) -> Option<String> {
	let name: String = path
		.chars()
		.take_while(|c| c.is_alphanumeric() || *c == '_')
		.collect();
	(!name.is_empty() && name != "self").then_some(name)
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
