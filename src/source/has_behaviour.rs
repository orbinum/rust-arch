// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `has_behaviour`: whether `code` holds a `fn` with a body. A trait's signatures, types and
//! constant tables are not behaviour, nor is what an attribute line names.
//!
//! `opens_a_body`: whether a `fn` opens a body (`{`) before it ends (`;`), at the
//! signature's own depth, so `[u8; 4]` in a parameter does not end it.

pub fn has_behaviour(code: &[(usize, String)]) -> bool {
	let text: String = code
		.iter()
		.filter(|(_, line)| !line.trim_start().starts_with("#["))
		.map(|(_, line)| line.as_str())
		.collect::<Vec<_>>()
		.join("\n");
	text.match_indices("fn ").any(|(at, _)| {
		let starts_a_word = text[..at]
			.chars()
			.next_back()
			.is_none_or(|c| !c.is_alphanumeric() && c != '_');
		starts_a_word && opens_a_body(&text[at..])
	})
}

fn opens_a_body(signature: &str) -> bool {
	let mut depth = 0i32;
	let mut previous = ' ';
	for c in signature.chars() {
		match c {
			'(' | '[' | '<' => depth += 1,
			'>' if previous == '-' => {}
			')' | ']' | '>' => depth -= 1,
			'{' if depth <= 0 => return true,
			';' if depth <= 0 => return false,
			_ => {}
		}
		previous = c;
	}
	false
}

#[cfg(test)]
mod tests {
	use super::has_behaviour;
	use crate::source::RustFile;

	fn check(text: &str) -> bool {
		has_behaviour(&RustFile::from_source("src/a.rs", text).code())
	}

	#[test]
	fn a_function_with_a_body_is_behaviour() {
		assert!(check("pub fn a() {}"));
		assert!(check("pub trait A {\n\tfn a() -> bool {\n\t\ttrue\n\t}\n}"));
	}

	#[test]
	fn signatures_types_and_constants_are_not() {
		assert!(!check(
			"pub trait A {\n\tfn a(x: u8)\n\t\t-> bool;\n\tfn b();\n}"
		));
		assert!(!check("pub struct A;\npub const B: u8 = 1;"));
	}

	#[test]
	fn a_semicolon_inside_the_signature_does_not_end_it() {
		assert!(check("pub fn a(x: [u8; 4]) -> u8 {\n\tx[0]\n}"));
		assert!(check(
			"pub fn a(f: impl Fn(u8) -> u8, x: [u8; 4]) -> [u8; 4] {\n\tx\n}"
		));
	}
}
