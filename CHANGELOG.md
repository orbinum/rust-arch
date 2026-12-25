# Changelog

All notable changes to `orbinum-arch` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD` in the commit that sets that
version in `Cargo.toml`: the release refuses a version with no section.

## [Unreleased]

### Fixed

- `layers` reports an unranked top module written as a folder at its `mod.rs` too. Only a
  folder that `layers` ranks something inside (`"foundation/primitives"`) has a barrel that
  is exempt. Every file of an unranked folder is now reported under the folder's name.
- `*` in `ignore` no longer matches the crate at the root (`.`), so `coverage` reports that
  crate when it is not declared. `.` and `**` match it.
- `barrels` lets a binary's `src/main.rs` hold an `async fn main`.
- Raw strings on one line (`r"…"`, `r#"…"#`, and their `br` and `cr` forms) end where Rust
  ends them: a quote inside `r#"…"#` no longer exposes the rest as code, nor does the
  backslash of `r"\"` hide the code after it.

## [0.1.0] - 2026-12-24

### Added

- **`orbinum-arch`: Orbinum's architecture rules over a repository's Rust sources.** It
  prints one line per violation (`file:line [rule] what is wrong`) and a last line with the
  count, and exits 1 when there is any, 2 when it could not check. The rules: `header`,
  `comments`, `responsibility`, `barrels`, `layers`, `inline_tests`, `mirror`, `test_layout`,
  `forbid_unsafe` and `coverage`.
- **`arch.toml`** describes a repository: the crates to check with their layers and
  exceptions, `presets` they share, where unit tests live (`tests = "inline"` or
  `"mirror"`), and the crates to `ignore`. A crate in neither list is a violation.
- `check_workspace`, `check_crate`, `load_config` and each rule are public, for use from code.
