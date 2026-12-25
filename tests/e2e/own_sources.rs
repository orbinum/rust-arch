// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! The `orbinum-arch` binary finds nothing wrong in this repository.

use std::process::Command;

#[test]
fn this_repository_follows_its_rules() {
	let output = Command::new(env!("CARGO_BIN_EXE_orbinum-arch"))
		.args(["--root", env!("CARGO_MANIFEST_DIR")])
		.output()
		.expect("the binary runs");
	assert!(
		output.status.success(),
		"{}{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}
