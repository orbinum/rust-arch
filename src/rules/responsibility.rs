// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `responsibility`: a source file holds at most one public item: one `fn`, or one type
//! (`struct`, `enum`, `union`, `trait`) with its `impl`s. Public constants and type aliases
//! do not count: a table of constants, or of aliases, that describe one thing together is
//! one responsibility. Items are counted at the top level only; barrels are left to
//! `barrels`.

use super::Violation;
use crate::source::RustFile;

const ITEMS: &[&str] = &[
	"fn ",
	"async fn ",
	"const fn ",
	"unsafe fn ",
	"struct ",
	"enum ",
	"union ",
	"trait ",
];

pub fn responsibility(file: &RustFile) -> Vec<Violation> {
	if file.is_barrel() {
		return Vec::new();
	}
	let items: Vec<(usize, String)> = file
		.body()
		.filter_map(|(number, line)| public_item(line).map(|name| (number, name)))
		.collect();
	if items.len() <= 1 {
		return Vec::new();
	}
	let names: Vec<&str> = items.iter().map(|(_, name)| name.as_str()).collect();
	vec![Violation::new(
		&file.rel,
		items[1].0,
		"responsibility",
		format!(
			"{} public items ({}): one per file",
			items.len(),
			names.join(", ")
		),
	)]
}

fn public_item(line: &str) -> Option<String> {
	let rest = ["pub(crate) ", "pub "]
		.iter()
		.find_map(|prefix| line.strip_prefix(prefix))?;
	let after = ITEMS.iter().find_map(|kind| rest.strip_prefix(kind))?;
	let name: String = after
		.chars()
		.take_while(|c| c.is_alphanumeric() || *c == '_')
		.collect();
	Some(name)
}

#[cfg(test)]
mod tests {
	use super::responsibility;
	use crate::{source::RustFile, testing::SL};

	fn check(text: &str) -> Vec<String> {
		responsibility(&RustFile::from_source(
			"src/a.rs",
			&format!("{SL}! a\n{text}"),
		))
		.iter()
		.map(|violation| violation.message.clone())
		.collect()
	}

	#[test]
	fn passes_one_item_with_its_impls_and_helpers() {
		let text = [
			"pub const SIZE: usize = 3;",
			"pub const OTHER: usize = 4;",
			"pub struct A;",
			"impl A {",
			"    pub fn new() -> Self { A }",
			"    pub fn size(&self) -> usize { SIZE }",
			"}",
			"fn helper() {}",
		]
		.join("\n");
		assert!(check(&text).is_empty());
	}

	#[test]
	fn flags_a_second_public_item() {
		let found = check("pub fn a() {}\npub(crate) struct B;\nfn c() {}");
		assert_eq!(found.len(), 1);
		assert!(found[0].contains("a, B"), "{}", found[0]);
	}

	#[test]
	fn counts_every_kind_of_item() {
		for second in [
			"pub enum E {}",
			"pub trait T {}",
			"pub union U { a: u8 }",
			"pub const fn f() {}",
		] {
			assert_eq!(
				check(&format!("pub fn a() {{}}\n{second}")).len(),
				1,
				"{second}"
			);
		}
	}

	#[test]
	fn a_table_of_aliases_is_one_responsibility() {
		let text = "pub type A = u8;\npub type B = u16;\npub struct C;";
		assert!(check(text).is_empty());
	}

	#[test]
	fn helpers_inside_the_tests_module_do_not_count() {
		let text = "pub fn a() {}\n#[cfg(test)]\nmod tests {\n\tpub fn helper() {}\n}";
		assert!(check(text).is_empty());
	}

	#[test]
	fn skips_barrels() {
		let file = RustFile::from_source("src/lib.rs", "//! a\npub fn a() {}\npub fn b() {}");
		assert!(responsibility(&file).is_empty());
	}
}
