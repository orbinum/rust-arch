// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `item_of`: the item a line of `code` declares: whether it is public (`pub`, or
//! `pub(…)` beyond the file itself), its keyword, and its name, empty for an `impl` and
//! an `extern` block. Its qualifiers are read past, whatever their order (`const unsafe
//! extern "C" fn`). Nothing when the line declares none: a `use`, a `mod`, an `extern
//! crate`, a statement.
//!
//! `visibility`: whether `code` starts with a public visibility, and what follows it.
//!
//! `word`: the identifier `text` starts with, empty when it starts with none.

pub fn item_of(code: &str) -> Option<(bool, &'static str, &str)> {
	let (public, mut rest) = visibility(code);
	loop {
		rest = rest.trim_start();
		let keyword = word(rest);
		let after = &rest[keyword.len()..];
		let spaced = after.starts_with(char::is_whitespace);
		let next = word(after.trim_start());
		let kind = match keyword {
			"async" | "unsafe" | "safe" | "auto" | "default" if spaced => {
				rest = after;
				continue;
			}
			"const" if matches!(next, "fn" | "async" | "unsafe" | "extern") => {
				rest = after;
				continue;
			}
			"extern" => {
				let abi = after.trim_start();
				rest = match abi.strip_prefix('"') {
					Some(open) => open.split_once('"')?.1.trim_start(),
					None => abi,
				};
				if rest.starts_with('{') {
					return Some((public, "extern", ""));
				}
				continue;
			}
			"impl" if spaced || after.starts_with('<') => return Some((public, "impl", "")),
			"macro_rules" if after.starts_with('!') => {
				return Some((public, "macro", word(after[1..].trim_start())));
			}
			"fn" => "fn",
			"struct" => "struct",
			"enum" => "enum",
			"union" => "union",
			"trait" => "trait",
			"type" => "type",
			"const" => "const",
			"static" => "static",
			_ => return None,
		};
		return (spaced && !next.is_empty()).then_some((public, kind, next));
	}
}

fn visibility(code: &str) -> (bool, &str) {
	let Some(after) = code.strip_prefix("pub") else {
		return (false, code);
	};
	match after
		.strip_prefix('(')
		.and_then(|open| open.split_once(')'))
	{
		Some((scope, rest)) => (scope.trim() != "self", rest),
		None if after.starts_with(char::is_whitespace) => (true, after),
		None => (false, code),
	}
}

fn word(text: &str) -> &str {
	let end = text
		.find(|c: char| !(c.is_alphanumeric() || c == '_'))
		.unwrap_or(text.len());
	&text[..end]
}

#[cfg(test)]
mod tests {
	use super::item_of;

	#[test]
	fn reads_every_kind_of_item() {
		for (line, item) in [
			("fn a() {}", (false, "fn", "a")),
			("pub struct A;", (true, "struct", "A")),
			("pub(crate) enum A {}", (true, "enum", "A")),
			("pub(super) union A {}", (true, "union", "A")),
			("pub(in crate::x) trait A {}", (true, "trait", "A")),
			("pub(self) type A = u8;", (false, "type", "A")),
			("const _: () = ();", (false, "const", "_")),
			("static A: u8 = 1;", (false, "static", "A")),
			("impl<T> A<T> {", (false, "impl", "")),
			("unsafe impl Send for A {}", (false, "impl", "")),
			("macro_rules! a {", (false, "macro", "a")),
			("extern \"C\" {", (false, "extern", "")),
		] {
			assert_eq!(item_of(line), Some(item), "{line}");
		}
	}

	#[test]
	fn reads_past_the_qualifiers() {
		for line in [
			"pub async fn a() {}",
			"pub const fn a() {}",
			"pub async unsafe fn a() {}",
			"pub const unsafe extern \"C\" fn a() {}",
			"pub extern fn a() {}",
		] {
			assert_eq!(item_of(line), Some((true, "fn", "a")), "{line}");
		}
		assert_eq!(item_of("pub unsafe trait A {}"), Some((true, "trait", "A")));
	}

	#[test]
	fn nothing_for_what_is_no_item() {
		for line in [
			"",
			"use a::b;",
			"pub mod a;",
			"extern crate alloc;",
			"unsafe { a() }",
			"const { a() }",
			"public();",
			"union = 1;",
			"function(a);",
			"}",
		] {
			assert_eq!(item_of(line), None, "{line}");
		}
	}
}
