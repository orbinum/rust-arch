// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `load_config`: the `arch.toml` at a repository's `root`. A repository without one, or
//! with one `parse_config` refuses, is an error naming the file.

use std::{fs, io, path::Path};

use super::{parse_config, ArchConfig};

pub fn load_config(root: &Path) -> io::Result<ArchConfig> {
	let path = root.join("arch.toml");
	let text = fs::read_to_string(&path)
		.map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
	parse_config(&text).map_err(|message| {
		io::Error::new(
			io::ErrorKind::InvalidData,
			format!("{}: {message}", path.display()),
		)
	})
}

#[cfg(test)]
mod tests {
	use super::load_config;
	use crate::testing::temp_tree;

	#[test]
	fn reads_the_file_at_the_root() {
		let root = temp_tree("load-config", &[("arch.toml", "ignore = [\"vendor/*\"]")]);
		assert_eq!(load_config(&root).unwrap().ignore, ["vendor/*"]);
	}

	#[test]
	fn names_the_file_it_cannot_use() {
		let missing = temp_tree("load-config-missing", &[]);
		let refused = temp_tree("load-config-refused", &[("arch.toml", "nope = 1")]);
		for root in [missing, refused] {
			let error = load_config(&root).unwrap_err().to_string();
			assert!(error.contains("arch.toml"), "{error}");
		}
	}
}
