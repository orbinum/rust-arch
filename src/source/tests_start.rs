// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `tests_start`: the index, in a file's code, of the `#[cfg(test)]` that opens its inline
//! `mod tests { … }`; nothing when the file has none. Other attributes may stand between
//! the two.

pub fn tests_start(code: &[(usize, String)]) -> Option<usize> {
	(0..code.len()).find(|&at| code[at].1.trim() == "#[cfg(test)]" && opens_tests(&code[at + 1..]))
}

fn opens_tests(code: &[(usize, String)]) -> bool {
	let mut depth = 0i64;
	for (_, line) in code {
		let line = line.trim();
		if depth == 0 && !line.starts_with("#[") {
			return line == "mod tests {";
		}
		depth += line.matches('[').count() as i64 - line.matches(']').count() as i64;
	}
	false
}

#[cfg(test)]
mod tests {
	use super::tests_start;
	use crate::source::RustFile;

	#[test]
	fn finds_the_attribute_of_the_tests_module() {
		let file = RustFile::from_source("src/a.rs", "fn a() {}\n#[cfg(test)]\nmod tests {\n}");
		assert_eq!(tests_start(&file.code()), Some(1));
	}

	#[test]
	fn reads_past_the_attributes_in_between() {
		for attribute in [
			"#[allow(dead_code)]",
			"#[allow(\n\tdead_code,\n\tunused\n)]",
		] {
			let text = format!("fn a() {{}}\n#[cfg(test)]\n{attribute}\nmod tests {{\n}}");
			let file = RustFile::from_source("src/a.rs", &text);
			assert_eq!(tests_start(&file.code()), Some(1), "{attribute}");
		}
		let other = "#[cfg(test)]\n#[allow(dead_code)]\nfn a() {}\nmod tests {\n}";
		assert_eq!(
			tests_start(&RustFile::from_source("src/a.rs", other).code()),
			None
		);
	}

	#[test]
	fn nothing_without_an_inline_module() {
		let file = RustFile::from_source("src/a.rs", "#[cfg(test)]\nmod tests;\nmod tests {");
		assert_eq!(tests_start(&file.code()), None);
	}
}
