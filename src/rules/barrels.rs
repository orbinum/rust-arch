// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `barrels`: a barrel (`lib.rs`, `main.rs`, `mod.rs`) declares modules and re-exports
//! them, and holds no item: no `fn`, `struct`, `enum`, `impl`, `trait`, `type`, `const`,
//! `static` or macro, public or not. A binary's `src/main.rs` may hold its `fn main`,
//! `async` or not: the entry point the compiler asks for there.

use super::Violation;
use crate::source::{code_only, RustFile};

const ITEMS: &[&str] = &[
	"fn ",
	"async fn ",
	"const fn ",
	"unsafe fn ",
	"struct ",
	"enum ",
	"union ",
	"impl ",
	"impl<",
	"unsafe impl",
	"trait ",
	"type ",
	"const ",
	"static ",
	"macro_rules!",
];

const ENTRY_POINTS: &[&str] = &["fn main(", "async fn main("];

pub fn barrels(file: &RustFile) -> Vec<Violation> {
	if !file.is_barrel() {
		return Vec::new();
	}
	let entry_point = file.rel == "src/main.rs";
	file.body()
		.filter(|(_, line)| {
			let code = code_only(line);
			let item = strip_visibility(code.trim_start());
			ITEMS.iter().any(|start| item.starts_with(start))
				&& !(entry_point && ENTRY_POINTS.iter().any(|start| item.starts_with(start)))
		})
		.map(|(number, _)| {
			Violation::new(
				&file.rel,
				number,
				"barrels",
				"a barrel holds an item: move it to a file of its own",
			)
		})
		.collect()
}

fn strip_visibility(code: &str) -> &str {
	["pub(crate) ", "pub(super) ", "pub "]
		.iter()
		.find_map(|prefix| code.strip_prefix(prefix))
		.unwrap_or(code)
}

#[cfg(test)]
mod tests {
	use super::barrels;
	use crate::{source::RustFile, testing::SL};

	fn flagged(rel: &str, body: &str) -> usize {
		barrels(&RustFile::from_source(rel, &format!("{SL}! b\n{body}"))).len()
	}

	#[test]
	fn passes_declarations_and_reexports() {
		let body = "#![no_std]\npub mod a;\nmod b;\npub use a::A;\n#[cfg(test)]\nmod tests;";
		assert_eq!(flagged("src/lib.rs", body), 0);
	}

	#[test]
	fn flags_every_item_in_a_barrel() {
		let body = "fn a() {}\npub struct B;\nimpl B {}\npub(crate) const C: u8 = 1;\nmacro_rules! d { () => {} }";
		assert_eq!(flagged("src/x/mod.rs", body), 5);
	}

	#[test]
	fn a_binary_may_hold_its_main() {
		assert_eq!(flagged("src/main.rs", "mod cli;\nfn main() {}"), 0);
		assert_eq!(flagged("src/main.rs", "fn other() {}"), 1);
		assert_eq!(flagged("tests/e2e/main.rs", "fn main() {}"), 1);
	}

	#[test]
	fn a_binary_may_hold_an_async_main() {
		let body = "mod cli;\n#[tokio::main]\nasync fn main() {}";
		assert_eq!(flagged("src/main.rs", body), 0);
		for rel in ["src/lib.rs", "src/x/mod.rs", "tests/e2e/main.rs"] {
			assert_eq!(flagged(rel, body), 1, "{rel}");
		}
		for other in [
			"async fn other() {}",
			"async fn main_loop() {}",
			"fn mainly() {}",
		] {
			assert_eq!(flagged("src/main.rs", other), 1, "{other}");
		}
	}

	#[test]
	fn skips_files_that_are_no_barrel() {
		assert_eq!(flagged("src/a.rs", "fn a() {}"), 0);
	}
}
