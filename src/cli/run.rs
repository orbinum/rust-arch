// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `run`: the command over `args`. It writes one line per violation and a last line with the
//! count to `out`, and what stopped it to `err`. Its exit code: 0 with no violation, 1 with
//! any, 2 when it could not check (wrong arguments, a config it refuses, a crate the config
//! does not list, a file it cannot read).

use std::{
	collections::BTreeSet,
	io::{self, Write},
};

use super::Options;
use crate::{
	check::{check_crate, check_workspace},
	config::load_config,
	rules::Violation,
};

const USAGE: &str = "\
Usage: orbinum-arch [--root <dir>] [crate]...

Checks the crates arch.toml lists, or only the ones named (`frame/evm`).

  --root <dir>    the repository (default: the current folder)
  -h, --help      this text
  -V, --version   the version
";

pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
	let asks = |long: &str, short: &str| args.iter().any(|arg| arg == long || arg == short);
	let written = if asks("--help", "-h") {
		write!(out, "{USAGE}").map(|()| 0)
	} else if asks("--version", "-V") {
		writeln!(out, "orbinum-arch {}", env!("CARGO_PKG_VERSION")).map(|()| 0)
	} else {
		find(args).and_then(|found| report(&found, out))
	};
	written.unwrap_or_else(|error| {
		let _ = writeln!(err, "arch: {error}");
		2
	})
}

fn find(args: &[String]) -> io::Result<Vec<Violation>> {
	let options = Options::parse(args).map_err(io::Error::other)?;
	let config = load_config(&options.root)?;
	if options.crates.is_empty() {
		return check_workspace(&options.root, &config);
	}
	let mut found = Vec::new();
	for name in &options.crates {
		let crate_config = config
			.crates
			.get(name)
			.ok_or_else(|| io::Error::other(format!("arch.toml lists no crate `{name}`")))?;
		if !options.root.join(name).join("Cargo.toml").is_file() {
			return Err(io::Error::other(format!("`{name}` holds no Cargo.toml")));
		}
		found.extend(check_crate(&options.root, name, crate_config)?);
	}
	Ok(found)
}

fn report(found: &[Violation], out: &mut dyn Write) -> io::Result<u8> {
	for violation in found {
		writeln!(out, "{violation}")?;
	}
	if found.is_empty() {
		writeln!(out, "arch: no violations")?;
		return Ok(0);
	}
	let files: BTreeSet<&str> = found.iter().map(|v| v.file.as_str()).collect();
	let plural = |count: usize, noun: &str| {
		let end = if count == 1 { "" } else { "s" };
		format!("{count} {noun}{end}")
	};
	writeln!(
		out,
		"arch: {} in {}",
		plural(found.len(), "violation"),
		plural(files.len(), "file")
	)?;
	Ok(1)
}

#[cfg(test)]
mod tests {
	use super::run;
	use crate::testing::{temp_tree, SL};

	fn call(args: &[&str]) -> (u8, String, String) {
		let args: Vec<String> = args.iter().map(ToString::to_string).collect();
		let (mut out, mut err) = (Vec::new(), Vec::new());
		let code = run(&args, &mut out, &mut err);
		let text = |bytes| String::from_utf8(bytes).unwrap();
		(code, text(out), text(err))
	}

	fn repository(label: &str) -> String {
		let good = format!("{SL}! g\n#![forbid(unsafe_code)]");
		let root = temp_tree(
			label,
			&[
				("arch.toml", "[crates.good]\n[crates.bad]\n[crates.gone]"),
				("good/Cargo.toml", "[package]"),
				("good/src/lib.rs", &good),
				("bad/Cargo.toml", "[package]"),
				("bad/src/lib.rs", ""),
			],
		);
		root.to_string_lossy().into_owned()
	}

	#[test]
	fn a_clean_crate_exits_0() {
		let root = repository("run-clean");
		let (code, out, _) = call(&["--root", &root, "good"]);
		assert_eq!((code, out.as_str()), (0, "arch: no violations\n"));
	}

	#[test]
	fn violations_exit_1_with_their_count() {
		let root = repository("run-broken");
		let (code, out, _) = call(&["--root", &root]);
		assert_eq!(code, 1);
		assert!(out.contains("bad/src/lib.rs:1 [header]"), "{out}");
		assert!(out.ends_with("arch: 3 violations in 2 files\n"), "{out}");
	}

	#[test]
	fn what_it_cannot_check_exits_2() {
		let root = repository("run-refused");
		for (args, why) in [
			(vec!["--fix"], "unknown option"),
			(vec!["--root", "/no/such/dir"], "arch.toml"),
			(vec!["--root", &root, "other"], "lists no crate `other`"),
			(vec!["--root", &root, "gone"], "holds no Cargo.toml"),
		] {
			let (code, out, err) = call(&args);
			assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
			assert!(err.contains(why), "{err}");
		}
	}

	#[test]
	fn tells_its_usage_and_version() {
		assert!(call(&["--help"]).1.starts_with("Usage: orbinum-arch"));
		assert!(call(&["-V"]).1.contains(env!("CARGO_PKG_VERSION")));
	}
}
