// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `Violation`: one broken rule: the file, the 1-based line (0 for the
//! file as a whole), the rule's name and what is wrong. Displays as
//! `file:line [rule] message`.
//!
//! `new`: a violation of `rule` in `file` at `line`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
	pub file: String,
	pub line: usize,
	pub rule: &'static str,
	pub message: String,
}

impl Violation {
	pub fn new(file: &str, line: usize, rule: &'static str, message: impl Into<String>) -> Self {
		Self {
			file: file.to_string(),
			line,
			rule,
			message: message.into(),
		}
	}
}

impl fmt::Display for Violation {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(
			f,
			"{}:{} [{}] {}",
			self.file, self.line, self.rule, self.message
		)
	}
}

#[cfg(test)]
mod tests {
	use super::Violation;

	#[test]
	fn displays_file_line_rule_and_message() {
		let violation = Violation::new("src/a.rs", 3, "header", "missing");
		assert_eq!(violation.to_string(), "src/a.rs:3 [header] missing");
	}
}
