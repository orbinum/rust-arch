// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `tests_start`: the index, in a file's code, of the `#[cfg(test)]` that opens its inline
//! `mod tests { … }`; nothing when the file has none.

pub fn tests_start(code: &[(usize, String)]) -> Option<usize> {
	code.windows(2)
		.position(|pair| pair[0].1.trim() == "#[cfg(test)]" && pair[1].1.trim() == "mod tests {")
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
	fn nothing_without_an_inline_module() {
		let file = RustFile::from_source("src/a.rs", "#[cfg(test)]\nmod tests;\nmod tests {");
		assert_eq!(tests_start(&file.code()), None);
	}
}
