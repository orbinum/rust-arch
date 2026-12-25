// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `header`: a file opens with its `//!` header: on its first line, or right after its
//! license preamble.

use super::Violation;
use crate::source::RustFile;

pub fn header(file: &RustFile) -> Vec<Violation> {
	if file.header_len() > 0 {
		return Vec::new();
	}
	vec![Violation::new(
		&file.rel,
		file.preamble_len() + 1,
		"header",
		"the file does not open with a `//!` header",
	)]
}

#[cfg(test)]
mod tests {
	use super::header;
	use crate::{source::RustFile, testing::SL};

	fn check(text: &str) -> usize {
		header(&RustFile::from_source("src/a.rs", text)).len()
	}

	#[test]
	fn passes_a_header_with_or_without_preamble() {
		assert_eq!(check(&format!("{SL}! a\nfn f() {{}}")), 0);
		assert_eq!(check(&format!("{SL} Copyright X\n\n{SL}! a")), 0);
	}

	#[test]
	fn flags_a_missing_header() {
		assert_eq!(check("fn f() {}"), 1);
		assert_eq!(check(&format!("{SL} Copyright X\n\nfn f() {{}}")), 1);
	}
}
