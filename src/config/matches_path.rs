// Copyright (C) Orbinum Technologies.
// SPDX-License-Identifier: Apache-2.0

//! `matches_path`: whether a crate's `path` matches `pattern`, folder by folder: `*` stands
//! for one folder and `**` for any number of them, none included. So `client/*` matches
//! `client/db`, and `frame/evm/**` matches `frame/evm` and every crate below it. The crate at
//! the root, `.`, is no folder deep: `.` and `**` match it, `*` does not.

pub fn matches_path(pattern: &str, path: &str) -> bool {
	matches(&folders(pattern), &folders(path))
}

fn folders(path: &str) -> Vec<&str> {
	path.split('/').filter(|folder| *folder != ".").collect()
}

fn matches(pattern: &[&str], path: &[&str]) -> bool {
	match pattern.split_first() {
		None => path.is_empty(),
		Some((&"**", rest)) => (0..=path.len()).any(|skipped| matches(rest, &path[skipped..])),
		Some((first, rest)) => path.split_first().is_some_and(|(folder, below)| {
			(*first == "*" || first == folder) && matches(rest, below)
		}),
	}
}

#[cfg(test)]
mod tests {
	use super::matches_path;

	#[test]
	fn a_plain_path_matches_itself_only() {
		assert!(matches_path("frame/evm", "frame/evm"));
		assert!(!matches_path("frame/evm", "frame/evm-chain-id"));
		assert!(!matches_path("frame/evm", "frame/evm/precompile"));
	}

	#[test]
	fn a_star_is_one_folder() {
		assert!(matches_path("client/*", "client/db"));
		assert!(!matches_path("client/*", "client"));
		assert!(!matches_path("client/*", "client/db/inner"));
	}

	#[test]
	fn two_stars_are_the_folder_and_everything_below() {
		for path in ["frame/evm", "frame/evm/a", "frame/evm/a/b"] {
			assert!(matches_path("frame/evm/**", path), "{path}");
		}
		assert!(!matches_path("frame/evm/**", "frame/evm-chain-id"));
		assert!(matches_path("**/fuzz", "a/b/fuzz"));
	}

	#[test]
	fn the_root_is_no_folder_deep() {
		for pattern in [".", "**", "**/**"] {
			assert!(matches_path(pattern, "."), "{pattern}");
		}
		for pattern in ["*", "*/**", "**/*", "runtime"] {
			assert!(!matches_path(pattern, "."), "{pattern}");
		}
		assert!(!matches_path(".", "runtime"));
	}
}
