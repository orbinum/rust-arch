// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! The `orbinum-arch` binary: `cli::run` over the process's arguments and streams.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	ExitCode::from(orbinum_arch::cli::run(
		&args,
		&mut std::io::stdout(),
		&mut std::io::stderr(),
	))
}
