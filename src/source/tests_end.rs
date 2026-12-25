// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `tests_end`: the index, in a file's code, of the line after the inline `mod tests { … }`
//! that opens at `start` (`tests_start`). The module closes at a `}` indented like its
//! `mod tests {`, once its braces are balanced; when literals over several lines leave
//! them unbalanced, at the last such `}`.

pub fn tests_end(code: &[(usize, String)], start: usize) -> usize {
	let Some(open) = (start..code.len()).find(|&at| code[at].1.trim() == "mod tests {") else {
		return code.len();
	};
	let line = code[open].1.as_str();
	let indent = &line[..line.len() - line.trim_start().len()];
	let mut depth = 0i64;
	let mut last = None;
	for (at, (_, line)) in code.iter().enumerate().skip(open) {
		depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
		if line.strip_prefix(indent).map(str::trim_end) == Some("}") {
			if depth <= 0 {
				return at + 1;
			}
			last = Some(at + 1);
		}
	}
	last.unwrap_or(code.len())
}

#[cfg(test)]
mod tests {
	use super::tests_end;
	use crate::source::RustFile;

	fn end(text: &str) -> usize {
		tests_end(&RustFile::from_source("src/a.rs", text).code(), 0)
	}

	#[test]
	fn is_the_line_after_the_closing_brace() {
		let text = "#[cfg(test)]\nmod tests {\n\tfn a() {\n\t}\n}\nfn b() {\n}";
		assert_eq!(end(text), 5);
	}

	#[test]
	fn a_brace_inside_a_fixture_does_not_close_it() {
		let text =
			"#[cfg(test)]\nmod tests {\n\tconst A: &str = r\"\nfn a() {\n}\n\";\n}\nfn b() {}";
		assert_eq!(end(text), 7);
	}

	#[test]
	fn unbalanced_braces_end_at_the_last_that_fits() {
		let text = "#[cfg(test)]\nmod tests {\n\tconst A: &str = r\"\n{\n\";\n}\nfn b() {}";
		assert_eq!(end(text), 6);
	}

	#[test]
	fn a_module_never_closed_runs_to_the_end() {
		assert_eq!(end("#[cfg(test)]\nmod tests {\n\tfn a() {}"), 3);
	}
}
