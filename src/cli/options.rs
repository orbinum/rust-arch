// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `Options`: what the arguments ask: the repository's `root` (`--root <dir>`, else the
//! current folder) and the `crates` to check, by their path from it (every one when empty).
//! A crate may be written as a shell completes it (`frame/evm/`, `frame\evm`, `./runtime`).
//!
//! `parse`: the options in `args`, or what is wrong with them.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
	pub root: PathBuf,
	pub crates: Vec<String>,
}

impl Options {
	pub fn parse(args: &[String]) -> Result<Self, String> {
		let mut options = Self {
			root: PathBuf::from("."),
			crates: Vec::new(),
		};
		let mut args = args.iter();
		while let Some(arg) = args.next() {
			if arg == "--root" {
				let root = args.next().ok_or("--root takes a folder")?;
				options.root = PathBuf::from(root);
			} else if arg.starts_with('-') {
				return Err(format!("unknown option `{arg}`"));
			} else {
				options.crates.push(plain(arg));
			}
		}
		Ok(options)
	}
}

fn plain(path: &str) -> String {
	let path = path.replace('\\', "/");
	let path = path.trim_end_matches('/');
	path.strip_prefix("./").unwrap_or(path).to_string()
}

#[cfg(test)]
mod tests {
	use super::Options;

	fn parse(args: &[&str]) -> Result<Options, String> {
		Options::parse(&args.iter().map(ToString::to_string).collect::<Vec<_>>())
	}

	#[test]
	fn defaults_to_every_crate_of_the_current_folder() {
		let options = parse(&[]).unwrap();
		assert_eq!(options.root.to_str(), Some("."));
		assert!(options.crates.is_empty());
	}

	#[test]
	fn reads_the_root_and_the_crates() {
		let options = parse(&[
			"runtime",
			"--root",
			"../node",
			"frame\\evm\\",
			"./node",
			".",
		]);
		let options = options.unwrap();
		assert_eq!(options.root.to_str(), Some("../node"));
		assert_eq!(options.crates, ["runtime", "frame/evm", "node", "."]);
	}

	#[test]
	fn refuses_an_unknown_option_and_a_root_without_folder() {
		assert!(parse(&["--fix"]).unwrap_err().contains("--fix"));
		assert!(parse(&["--root"]).unwrap_err().contains("folder"));
	}
}
