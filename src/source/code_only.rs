// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `code_only`: `line` with the contents of its string and character literals replaced by
//! spaces, so that a `//` inside `"https://…"` or a `'"'` is not read as code. Quotes are
//! kept. A string left open is blanked to the end of the line.
//!
//! `raw_hashes`: how many `#` open the raw string whose first quote follows `before`
//! (`r"…"`, `br#"…"#`, `cr"…"`); nothing when that quote opens a plain string. A raw string
//! ends only at a quote with as many `#` after it, and a backslash in it escapes nothing.

pub fn code_only(line: &str) -> String {
	let chars: Vec<char> = line.chars().collect();
	let mut out = String::with_capacity(line.len());
	let mut i = 0;
	let mut in_string = false;
	while i < chars.len() {
		let c = chars[i];
		if in_string {
			if c == '\\' && i + 1 < chars.len() {
				out.push_str("  ");
				i += 2;
				continue;
			}
			if c == '"' {
				in_string = false;
				out.push('"');
			} else {
				out.push(' ');
			}
			i += 1;
			continue;
		}
		if let Some(hashes) = (c == '"').then(|| raw_hashes(&chars[..i])).flatten() {
			let close = (i + 1..chars.len())
				.find(|&at| chars[at] == '"' && hashes_at(chars[at + 1..].iter()) >= hashes);
			let end = close.unwrap_or(chars.len());
			out.push('"');
			out.extend(std::iter::repeat_n(' ', end - i - 1));
			out.extend(close.map(|_| '"'));
			i = end + 1;
			continue;
		}
		if c == '"' {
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

fn raw_hashes(before: &[char]) -> Option<usize> {
	let hashes = hashes_at(before.iter().rev());
	let prefix = before[..before.len() - hashes].strip_suffix(&['r'])?;
	let word = prefix
		.strip_suffix(&['b'])
		.or_else(|| prefix.strip_suffix(&['c']))
		.unwrap_or(prefix);
	let starts_a_word = word
		.last()
		.is_none_or(|c| !(c.is_alphanumeric() || *c == '_'));
	starts_a_word.then_some(hashes)
}

fn hashes_at<'a>(chars: impl Iterator<Item = &'a char>) -> usize {
	chars.take_while(|c| **c == '#').count()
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
	fn a_raw_string_ends_at_a_quote_with_its_hashes() {
		for (line, code) in [
			(r###"f(r#"a"b"#, c)"###, r###"f(r#"   "#, c)"###),
			(r###"f(r##"a"#b"##, c)"###, r###"f(r##"    "##, c)"###),
			(r###"f(br#"a"b"#, c)"###, r###"f(br#"   "#, c)"###),
			(r###"f(cr#"a"b"#, c)"###, r###"f(cr#"   "#, c)"###),
			(r###"f(r#""#, r"a", "b")"###, r###"f(r#""#, r" ", " ")"###),
		] {
			assert_eq!(code_only(line), code);
		}
	}

	#[test]
	fn a_backslash_in_a_raw_string_is_content() {
		assert_eq!(code_only(r#"f(r"\", c)"#), r#"f(r" ", c)"#);
		assert_eq!(code_only(r#"f(br"a\", c)"#), r#"f(br"  ", c)"#);
	}

	#[test]
	fn a_raw_string_left_open_is_blanked_to_the_end() {
		assert_eq!(code_only(r##"f(r#"a"b"##), r##"f(r#"   "##);
	}

	#[test]
	fn only_the_raw_prefixes_make_a_string_raw() {
		assert_eq!(code_only(r#"f(b"\"a", c)"#), r#"f(b"   ", c)"#);
		assert_eq!(code_only(r#"for"\"a", c"#), r#"for"   ", c"#);
	}

	#[test]
	fn leaves_lifetimes_alone() {
		assert_eq!(code_only("fn f<'a>(x: &'a u8)"), "fn f<'a>(x: &'a u8)");
	}
}
