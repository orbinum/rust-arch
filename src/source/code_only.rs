// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `code_only`: `line` with the contents of its string and character literals replaced by
//! spaces, so that a `//` inside `"https://…"` or a `'"'` is not read as code. Quotes are
//! kept; one-line raw strings close on a quote with the opening number of hashes.

pub fn code_only(line: &str) -> String {
	let chars: Vec<char> = line.chars().collect();
	let mut out = String::with_capacity(line.len());
	let mut i = 0;
	let mut in_string = false;
	let mut raw = None;
	while i < chars.len() {
		let c = chars[i];
		if in_string {
			if raw.is_none() && c == '\\' && i + 1 < chars.len() {
				out.push_str("  ");
				i += 2;
				continue;
			}
			if c == '"' && raw.is_none_or(|hashes| chars[i + 1..].starts_with(hashes)) {
				in_string = false;
				out.push('"');
			} else {
				out.push(' ');
			}
			i += 1;
			continue;
		}
		if c == '"' {
			let prefix = &chars[..i];
			let hashes = prefix.iter().rev().take_while(|&&c| c == '#').count();
			let (before, delimiter) = prefix.split_at(i - hashes);
			raw = before.ends_with(&['r']).then_some(delimiter);
			in_string = true;
			out.push('"');
			i += 1;
			continue;
		}
		if c == '\'' {
			let close = if chars.get(i + 1) == Some(&'\\') {
				i + 3
			} else {
				i + 2
			};
			if chars.get(close) == Some(&'\'') {
				out.push('\'');
				out.extend(std::iter::repeat_n(' ', close - i - 1));
				out.push('\'');
				i = close + 1;
				continue;
			}
		}
		out.push(c);
		i += 1;
	}
	out
}

#[cfg(test)]
mod tests {
	use super::code_only;
	use crate::testing::SL;

	#[test]
	fn blanks_strings_and_keeps_their_quotes() {
		let line = format!("let a = \"x{SL}y\";");
		assert_eq!(code_only(&line), "let a = \"    \";");
	}

	#[test]
	fn blanks_escapes_and_char_literals() {
		assert_eq!(
			code_only(r#"f("a\"b", '"', '\n')"#),
			r#"f("    ", ' ', '  ')"#
		);
	}

	#[test]
	fn raw_strings_end_only_at_their_matching_delimiter() {
		let line = r###"r##"a"#b"##; next()"###;
		assert_eq!(code_only(line), r###"r##"    "##; next()"###);
		assert_eq!(code_only(r#"br"\"; next()"#), r#"br" "; next()"#);
	}

	#[test]
	fn leaves_lifetimes_alone() {
		assert_eq!(code_only("fn f<'a>(x: &'a u8)"), "fn f<'a>(x: &'a u8)");
	}
}
