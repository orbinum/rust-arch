// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `comments`: after the preamble and the header, no line is a comment (`///`, `//`,
//! `//!`) and no code carries one at its end or opens a block comment. Literals are
//! blanked first (`code_only`), so `"https://…"` is not a comment.

use super::Violation;
use crate::source::{code_only, RustFile};

pub fn comments(file: &RustFile) -> Vec<Violation> {
	file.body()
		.filter_map(|(number, line)| {
			let code = code_only(line);
			let trimmed = code.trim_start();
			if trimmed.starts_with("//") {
				Some("a comment outside the header: say it in the header")
			} else if code.contains("//") {
				Some("a comment at the end of a line: say it in the header")
			} else if code.contains("/*") {
				Some("a block comment: say it in the header")
			} else {
				None
			}
			.map(|message| Violation::new(&file.rel, number, "comments", message))
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::comments;
	use crate::{source::RustFile, testing::SL};

	fn lines_flagged(body: &str) -> Vec<usize> {
		comments(&RustFile::from_source(
			"src/a.rs",
			&format!("{SL}! h\n{body}"),
		))
		.iter()
		.map(|violation| violation.line)
		.collect()
	}

	#[test]
	fn flags_every_kind_of_comment() {
		let body = [
			format!("{SL}/ doc"),
			format!("    {SL} note"),
			format!("{SL}! late"),
			format!("let a = 1; {SL} end"),
			"let b = /* x */ 2;".to_string(),
			"fn ok() {}".to_string(),
		]
		.join("\n");
		assert_eq!(lines_flagged(&body), [2, 3, 4, 5, 6]);
	}

	#[test]
	fn passes_slashes_inside_literals() {
		let body = [
			"let url = \"https:\u{2f}/orbinum.io\";",
			"let glob = \"a/*b\";",
			"use a::*;",
		]
		.join("\n");
		assert!(lines_flagged(&body).is_empty());
	}

	#[test]
	fn the_license_preamble_is_no_comment() {
		let text =
			format!("{SL} Copyright X\n{SL} SPDX-License-Identifier: MIT\n\n{SL}! h\nfn a() {{}}");
		assert!(comments(&RustFile::from_source("src/a.rs", &text)).is_empty());
	}
}
