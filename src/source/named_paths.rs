// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `named_paths`: every path in `code` that starts at `crate`, `self` or `super`, written
//! from the crate root (`super::b::X` in the module `a` is `b`, `X`), with its line.
//! `module` is the module `code` sits in; the inline modules it opens (`mod x { … }`) are
//! followed. A `use` group gives a path per name, a glob ends in `*`, a macro's name in
//! `!`, and `r#type` is `type`. A path to the crate root itself is empty.
//!
//! `resolved`: `path`, as written in the module `here`, from the crate root.
//!
//! `tree`: the paths of the `use` tree (or of the plain path) `text` starts with, and the
//! text after it.
//!
//! `word`: the identifier `text` starts with, empty when it starts with none.

pub fn named_paths(code: &[(usize, String)], module: &[String]) -> Vec<(usize, Vec<String>)> {
	let lines: Vec<&str> = code.iter().map(|(_, line)| line.as_str()).collect();
	let text = lines.join("\n");
	let mut found = Vec::new();
	let mut blocks: Vec<Option<String>> = Vec::new();
	let mut opening = None;
	let mut index = 0;
	let mut rest = text.as_str();
	while let Some(c) = rest.chars().next() {
		let name = word(rest);
		let mut after = &rest[name.len().max(c.len_utf8())..];
		match name {
			"crate" | "self" | "super" if after.trim_start().starts_with("::") => {
				let here: Vec<String> = module
					.iter()
					.chain(blocks.iter().flatten())
					.cloned()
					.collect();
				let (paths, end) = tree(rest);
				let line = code.get(index).map_or(0, |(number, _)| *number);
				found.extend(paths.iter().map(|path| (line, resolved(path, &here))));
				after = end;
			}
			"mod" => {
				let inner = word(after.trim_start());
				let body = after.trim_start()[inner.len()..].trim_start();
				opening = body.starts_with('{').then(|| inner.to_string());
			}
			"" if c == '{' => blocks.push(opening.take()),
			"" if c == '}' => {
				blocks.pop();
			}
			_ => {}
		}
		index += rest[..rest.len() - after.len()].matches('\n').count();
		rest = after;
	}
	found
}

fn resolved(path: &[String], here: &[String]) -> Vec<String> {
	let from_root = path.first().is_some_and(|first| first == "crate");
	let mut full = if from_root { Vec::new() } else { here.to_vec() };
	for segment in path {
		match segment.as_str() {
			"crate" | "self" => {}
			"super" => {
				full.pop();
			}
			_ => full.push(segment.clone()),
		}
	}
	full
}

fn tree(text: &str) -> (Vec<Vec<String>>, &str) {
	let text = text.trim_start();
	if let Some(mut rest) = text.strip_prefix('{') {
		let mut paths = Vec::new();
		loop {
			rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
			if rest.is_empty() {
				return (paths, rest);
			}
			if let Some(after) = rest.strip_prefix('}') {
				return (paths, after);
			}
			let (inner, after) = tree(rest);
			paths.extend(inner);
			rest = &after[after.find([',', '}']).unwrap_or(after.len())..];
		}
	}
	if let Some(rest) = text.strip_prefix('*') {
		return (vec![vec!["*".to_string()]], rest);
	}
	let text = text.strip_prefix("r#").unwrap_or(text);
	let name = word(text);
	let rest = &text[name.len()..];
	if name.is_empty() {
		return (vec![Vec::new()], rest);
	}
	if let Some(after) = rest.trim_start().strip_prefix("::") {
		let (inner, end) = tree(after);
		let paths = inner
			.into_iter()
			.map(|path| [vec![name.to_string()], path].concat())
			.collect();
		return (paths, end);
	}
	if rest.starts_with('!') && !rest.starts_with("!=") {
		return (vec![vec![format!("{name}!")]], &rest[1..]);
	}
	(vec![vec![name.to_string()]], rest)
}

fn word(text: &str) -> &str {
	let end = text
		.find(|c: char| !(c.is_alphanumeric() || c == '_'))
		.unwrap_or(text.len());
	&text[..end]
}

#[cfg(test)]
mod tests {
	use super::named_paths;

	fn paths(text: &str) -> Vec<String> {
		let code: Vec<(usize, String)> = text
			.lines()
			.enumerate()
			.map(|(i, line)| (i + 1, line.to_string()))
			.collect();
		named_paths(&code, &["a".to_string(), "b".to_string()])
			.into_iter()
			.map(|(line, path)| format!("{line} {}", path.join("::")))
			.collect()
	}

	#[test]
	fn resolves_each_start_from_the_crate_root() {
		let text = "use crate::x::Y;\nuse self::x::Y;\nuse super::x::Y;\nuse super::super::x::Y;";
		assert_eq!(
			paths(text),
			["1 x::Y", "2 a::b::x::Y", "3 a::x::Y", "4 x::Y"]
		);
	}

	#[test]
	fn reads_groups_across_lines_with_the_line_they_start_at() {
		let text = "fn f() {}\nuse crate::{\n\tx::{self, Y as Z, w::*},\n\tV,\n};\nuse crate::t;";
		assert_eq!(paths(text), ["2 x", "2 x::Y", "2 x::w::*", "2 V", "6 t"]);
	}

	#[test]
	fn follows_inline_modules() {
		let text =
			"mod c {\n\tuse super::x;\n\tfn f() { if a {} }\n\tuse super::y;\n}\nuse super::z;";
		assert_eq!(paths(text), ["2 a::b::x", "4 a::b::y", "6 a::z"]);
	}

	#[test]
	fn reads_macros_raw_names_globs_and_generics() {
		let text = "crate::m!(a);\ncrate::r#type::X;\nuse crate::*;\ncrate::X::<u8>::new();\nif crate::x != 1 {}";
		assert_eq!(paths(text), ["1 m!", "2 type::X", "3 *", "4 X", "5 x"]);
	}

	#[test]
	fn passes_over_what_starts_no_path() {
		let text = "self.a();\npub(crate) fn f(&self) {}\npub(super) struct S;\nuse my_crate::x;\nuse check_super::y;";
		assert!(paths(text).is_empty());
	}

	#[test]
	fn an_unfinished_group_ends_with_the_text() {
		assert_eq!(paths("use crate::{x, y::{z"), ["1 x", "1 y::z"]);
	}
}
