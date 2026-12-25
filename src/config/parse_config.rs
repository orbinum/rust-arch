// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `parse_config`: an `ArchConfig` from the text of `arch.toml`, or why it is refused: an
//! unknown field, a value of another type, a preset no table defines, a path that is not
//! the plain form (`frame/evm`: no `./`, no `\`, no `/` at its ends), a wildcard that is
//! only part of a folder's name, or an `untested` or `generated` prefix that is not such a
//! path (one `/` may end it): an empty one would leave out the whole crate.
//!
//! `File`, `Entry`: the file as written. `tests` at the top is every crate's default.
//!
//! `resolve`: a crate's entry over its preset: `layers` are joined, the crate's rank winning;
//! `untested` and `generated` are added to the preset's; `tests` and `allow-unsafe` replace
//! the preset's when the crate sets them.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{ArchConfig, CrateConfig, TestStyle};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct File {
	tests: TestStyle,
	ignore: Vec<String>,
	presets: BTreeMap<String, Entry>,
	crates: BTreeMap<String, Entry>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default, rename_all = "kebab-case")]
struct Entry {
	preset: Option<String>,
	tests: Option<TestStyle>,
	layers: BTreeMap<String, u8>,
	untested: Vec<String>,
	generated: Vec<String>,
	allow_unsafe: Option<bool>,
}

pub fn parse_config(text: &str) -> Result<ArchConfig, String> {
	let file: File = toml::from_str(text).map_err(|error| error.to_string())?;
	if let Some(name) = file
		.presets
		.iter()
		.find_map(|(name, preset)| preset.preset.as_ref().map(|_| name))
	{
		return Err(format!("presets.{name}: a preset takes no preset"));
	}
	for pattern in &file.ignore {
		check_path(pattern).map_err(|why| format!("ignore: `{pattern}` {why}"))?;
		if pattern
			.split('/')
			.any(|folder| folder.contains('*') && folder != "*" && folder != "**")
		{
			return Err(format!(
				"ignore: `{pattern}` uses `*` inside a folder's name: it stands for a whole one"
			));
		}
	}
	for (table, entries) in [("presets", &file.presets), ("crates", &file.crates)] {
		for (name, entry) in entries {
			for (field, prefixes) in [
				("untested", &entry.untested),
				("generated", &entry.generated),
			] {
				if let Some(prefix) = prefixes.iter().find(|prefix| !is_prefix(prefix)) {
					return Err(format!(
						"{table}.\"{name}\": {field}: `{prefix}` is not a path inside the crate like `src/mock/`"
					));
				}
			}
		}
	}
	let mut crates = BTreeMap::new();
	for (path, entry) in file.crates {
		check_path(&path).map_err(|why| format!("crates: `{path}` {why}"))?;
		if path.contains('*') {
			return Err(format!("crates: `{path}` is a pattern: name one crate"));
		}
		let config = resolve(entry, &file.presets, file.tests)
			.map_err(|why| format!("crates.\"{path}\": {why}"))?;
		crates.insert(path, config);
	}
	Ok(ArchConfig {
		ignore: file.ignore,
		crates,
	})
}

fn resolve(
	entry: Entry,
	presets: &BTreeMap<String, Entry>,
	tests: TestStyle,
) -> Result<CrateConfig, String> {
	let none = Entry::default();
	let preset = match &entry.preset {
		Some(name) => presets
			.get(name)
			.ok_or_else(|| format!("no preset is named `{name}`"))?,
		None => &none,
	};
	let mut layers = preset.layers.clone();
	layers.extend(entry.layers);
	Ok(CrateConfig {
		tests: entry.tests.or(preset.tests).unwrap_or(tests),
		layers,
		untested: [preset.untested.clone(), entry.untested].concat(),
		generated: [preset.generated.clone(), entry.generated].concat(),
		allow_unsafe: entry.allow_unsafe.or(preset.allow_unsafe).unwrap_or(false),
	})
}

fn is_prefix(prefix: &str) -> bool {
	let path = prefix.strip_suffix('/').unwrap_or(prefix);
	path != "." && check_path(path).is_ok()
}

fn check_path(path: &str) -> Result<(), &'static str> {
	let plain = path == "."
		|| (!path.contains('\\')
			&& path
				.split('/')
				.all(|folder| !folder.is_empty() && folder != "." && folder != ".."));
	if plain {
		Ok(())
	} else {
		Err("is not a path from the root like `frame/evm`")
	}
}

#[cfg(test)]
mod tests {
	use super::parse_config;
	use crate::config::TestStyle;

	#[test]
	fn an_empty_file_checks_no_crate() {
		let config = parse_config("").unwrap();
		assert!(config.ignore.is_empty() && config.crates.is_empty());
	}

	#[test]
	fn a_crate_adds_to_its_preset_and_overrides_it() {
		let text = [
			"tests = \"mirror\"",
			"[presets.pallet]",
			"layers = { types = 1, engine = 3 }",
			"untested = [\"src/mock/\"]",
			"allow-unsafe = true",
			"[crates.\"frame/a\"]",
			"preset = \"pallet\"",
			"tests = \"inline\"",
			"layers = { engine = 4, extra = 5 }",
			"untested = [\"src/extra/\"]",
			"generated = [\"src/weights/\"]",
			"allow-unsafe = false",
			"[crates.b]",
			"layers = { \"base/low\" = 1 }",
		]
		.join("\n");
		let config = parse_config(&text).unwrap();
		let a = &config.crates["frame/a"];
		let ranks: Vec<(&str, u8)> = a.layers.iter().map(|(k, v)| (k.as_str(), *v)).collect();
		assert_eq!(ranks, [("engine", 4), ("extra", 5), ("types", 1)]);
		assert_eq!(a.untested, ["src/mock/", "src/extra/"]);
		assert_eq!(a.generated, ["src/weights/"]);
		assert_eq!((a.tests, a.allow_unsafe), (TestStyle::Inline, false));
		let b = &config.crates["b"];
		assert_eq!(b.layers["base/low"], 1);
		assert_eq!(b.tests, TestStyle::Mirror);
	}

	#[test]
	fn refuses_what_it_does_not_understand() {
		for (text, why) in [
			("layer = 1", "unknown field"),
			("tests = \"both\"", "unknown variant"),
			("[crates.a]\nlayers = { x = -1 }", "invalid value"),
			("[crates.a]\npreset = \"none\"", "no preset"),
			("[presets.a]\npreset = \"b\"", "takes no preset"),
			("[crates.\"a/*\"]", "is a pattern"),
			("[crates.\"a/\"]", "is not a path"),
			("[crates.a]\ngenerated = [\"\"]", "not a path inside"),
			(
				"[crates.a]\nuntested = [\"src\\\\a.rs\"]",
				"not a path inside",
			),
			("[presets.a]\ngenerated = [\"./src\"]", "not a path inside"),
			("ignore = [\"./a\"]", "is not a path"),
			("ignore = [\"a/fp-*\"]", "whole one"),
		] {
			let error = parse_config(text).unwrap_err();
			assert!(error.contains(why), "{text}: {error}");
		}
	}
}
