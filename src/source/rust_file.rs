// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `RustFile`: one Rust source file as the rules read it.
//!
//! `rel` is the path inside its crate with `/` separators (`src/signature/mod.rs`); `lines`
//! are its lines, numbered from 1 by the rules.
//!
//! `load`: reads `path`, a file inside `crate_dir`; an error names it.
//!
//! `from_source`: a file from text, without the byte order mark it may open with.
//!
//! `preamble_len`: how many lines the license preamble spans: a leading block of `//`
//! lines that opens with a `Copyright` line, and the blank lines after it. Code taken
//! from Substrate and Frontier keeps its notices, as their licenses ask.
//!
//! `header_len`: how many lines the `//!` block after the preamble spans.
//!
//! `is_barrel`: `lib.rs`, `main.rs` or `mod.rs`: a file that only declares and
//! re-exports.
//!
//! `body`: the lines after the preamble and the header, with their 1-based numbers.
//!
//! `code`: the body with its literals blanked (`code_only`).

use std::{io, path::Path};

use super::code_only;

#[derive(Debug, Clone)]
pub struct RustFile {
	pub rel: String,
	pub lines: Vec<String>,
}

impl RustFile {
	pub fn load(crate_dir: &Path, path: &Path) -> io::Result<Self> {
		let text = std::fs::read_to_string(path).map_err(|error| {
			io::Error::new(error.kind(), format!("{}: {error}", path.display()))
		})?;
		let rel = path
			.strip_prefix(crate_dir)
			.unwrap_or(path)
			.to_string_lossy()
			.replace('\\', "/");
		Ok(Self::from_source(&rel, &text))
	}

	pub fn from_source(rel: &str, text: &str) -> Self {
		Self {
			rel: rel.to_string(),
			lines: text
				.strip_prefix('\u{feff}')
				.unwrap_or(text)
				.lines()
				.map(|line| line.trim_end_matches('\r').to_string())
				.collect(),
		}
	}

	pub fn preamble_len(&self) -> usize {
		let opens = self
			.lines
			.first()
			.is_some_and(|line| line.starts_with("// ") && line.contains("Copyright"));
		if !opens {
			return 0;
		}
		let notice = self
			.lines
			.iter()
			.take_while(|line| line.starts_with("//") && !line.starts_with("//!"))
			.count();
		let blank = self.lines[notice..]
			.iter()
			.take_while(|line| line.trim().is_empty())
			.count();
		notice + blank
	}

	pub fn header_len(&self) -> usize {
		self.lines
			.iter()
			.skip(self.preamble_len())
			.take_while(|line| line.starts_with("//!"))
			.count()
	}

	pub fn is_barrel(&self) -> bool {
		matches!(
			self.rel.rsplit('/').next(),
			Some("lib.rs" | "main.rs" | "mod.rs")
		)
	}

	pub fn body(&self) -> impl Iterator<Item = (usize, &str)> {
		self.lines
			.iter()
			.enumerate()
			.skip(self.preamble_len() + self.header_len())
			.map(|(i, line)| (i + 1, line.as_str()))
	}
	pub fn code(&self) -> Vec<(usize, String)> {
		self.body()
			.map(|(number, line)| (number, code_only(line)))
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::RustFile;
	use crate::testing::SL;

	fn file(text: &str) -> RustFile {
		RustFile::from_source("src/a.rs", text)
	}

	#[test]
	fn reads_preamble_header_and_body() {
		let text = format!("{SL} Copyright (C) X.\n{SL} SPDX-License-Identifier: MIT\n\n{SL}! h\n{SL}! i\nfn a() {{}}");
		let f = file(&text);
		assert_eq!(f.preamble_len(), 3);
		assert_eq!(f.header_len(), 2);
		assert_eq!(f.body().collect::<Vec<_>>(), [(6, "fn a() {}")]);
	}

	#[test]
	fn a_file_without_preamble_starts_with_its_header() {
		let f = file(&format!("{SL}! h\nfn a() {{}}"));
		assert_eq!((f.preamble_len(), f.header_len()), (0, 1));
	}

	#[test]
	fn a_leading_comment_without_copyright_is_no_preamble() {
		let f = file(&format!("{SL} note\n{SL}! h"));
		assert_eq!((f.preamble_len(), f.header_len()), (0, 0));
	}

	#[test]
	fn carriage_returns_are_dropped() {
		assert_eq!(file("a\r\nb").lines, ["a", "b"]);
	}

	#[test]
	fn a_byte_order_mark_is_dropped() {
		assert_eq!(file(&format!("\u{feff}{SL}! h")).header_len(), 1);
	}

	#[test]
	fn knows_its_barrels() {
		for barrel in ["src/lib.rs", "src/main.rs", "src/a/mod.rs"] {
			assert!(RustFile::from_source(barrel, "").is_barrel(), "{barrel}");
		}
		assert!(!file("").is_barrel());
	}

	#[test]
	fn code_is_the_body_without_its_literals() {
		let f = file(&format!("{SL}! h\nf(\"ab\");"));
		assert_eq!(f.code(), [(2, "f(\"  \");".to_string())]);
	}
}
