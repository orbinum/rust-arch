# orbinum-arch

Orbinum's architecture rules, checked over a repository's Rust sources.
`orbinum-arch` reads the crates that `arch.toml` lists and exits 1 on any
violation, one line each: `file:line [rule] what is wrong`. Its TypeScript
counterpart is [`@orbinum/arch`](https://github.com/orbinum/ts-arch).

## Rules

| Rule | What it asks |
| --- | --- |
| `header` | A file opens with its `//!` header, on its first line or right after its license notice (a block of `//` lines that starts with a `Copyright` line) |
| `comments` | That header is the file's only comment: no `///`, `//` or `/* */` below it |
| `responsibility` | A source file holds at most one public item: a function, or a type with its `impl`s. Any `pub` counts, `pub(super)` included; constants and type aliases do not |
| `barrels` | `lib.rs`, `main.rs` and `mod.rs` only declare modules and re-export them. A binary's `src/main.rs` may hold its `fn main`, `async` or not |
| `layers` | Each top module of `src/` is a layer with a rank, and names, through `crate::` or `super::`, only layers of a lower rank, never the crate root's re-exports (`crate::*` included; a macro called as `crate::name!` passes). Inline unit tests may name any layer |
| `inline_tests` | With `tests = "inline"`: a source file with behaviour ends with its `#[cfg(test)] mod tests { … }`, and no code follows it |
| `mirror` | With `tests = "mirror"`: `tests/unit/<path>.rs` tests `src/<path>.rs`, and every source file with behaviour has one |
| `test_layout` | `tests/` holds `e2e/` (one binary, `main.rs`) and `support/`; with `mirror`, `unit/` too, and both binaries exist. No loose test file |
| `forbid_unsafe` | Each crate root, `src/lib.rs` and `src/main.rs`, carries `#![forbid(unsafe_code)]`, alone or among other lints |
| `coverage` | Every crate of the repository is in `crates` or in `ignore`, and every entry of the config names a crate |

`header`, `comments` and `barrels` read `src/`, `tests/` and `examples/`; the
rest read `src/` or `tests/`. A file has behaviour when it holds a `fn` with a
body.

The rules read text, line by line, and do not parse Rust. A string that spans
lines is read as code, so one that holds `//` is reported as a comment.

## Config

`arch.toml`, at the repository's root:

```toml
tests = "inline"

# Vendored code, left as it came.
ignore = ["client/*", "frame/evm/**"]

[presets.pallet]
layers = { types = 1, weights = 1, pallet = 2, engine = 3, mock = 4 }
untested = ["src/pallet/", "src/mock/"]

[crates."frame/shielded-pool"]
preset = "pallet"
generated = ["src/weights/weight_info.rs"]

[crates.runtime]
# `impl_runtime_apis!` expands to `unsafe` entry points.
allow-unsafe = true
layers = { "foundation/primitives" = 1, "protocol/economy" = 2 }
```

| Field | Default | Meaning |
| --- | --- | --- |
| `tests` | `"inline"` | Where unit tests live, `"inline"` or `"mirror"`, for every crate that does not set its own |
| `ignore` | `[]` | Crates the rules leave alone, by path. `*` stands for one folder; `**` for any number of them, none included, so `frame/evm/**` covers `frame/evm` and every crate below it. The crate at the root is `.`, no folder deep: `.` and `**` match it, `*` does not |
| `crates` | `{}` | The crates to check, by their path from the root (`"."` for a crate at the root). A crate listed here is checked even where `ignore` matches it |
| `presets` | `{}` | Named entries that crates share through `preset` |

Each crate, and each preset, takes:

| Field | Meaning |
| --- | --- |
| `layers` | The rank of each layer: a top module of `src/`, or `"group/layer"` where layers are grouped in folders (the group's own `mod.rs` is a barrel, not a layer). A layer left out is a violation, so a new one is ranked on purpose |
| `tests` | This crate's own test style |
| `untested` | Source paths, by prefix, that need no unit test |
| `generated` | Paths, by prefix, that a tool writes: left out of every rule, though a unit test may mirror one |
| `allow-unsafe` | `true` when the crate roots need not forbid `unsafe` |

A crate's `layers` are joined to its preset's, its own rank winning; its
`untested` and `generated` are added to the preset's; `tests` and
`allow-unsafe` replace them.

A crate is any folder whose `Cargo.toml` has a `[package]`. Hidden folders,
`target` and `node_modules` are not entered. A config with an unknown field or a
wrong value is refused.

## Use

```sh
cargo install orbinum-arch --version 0.2.0 --locked

orbinum-arch                      # every crate arch.toml lists
orbinum-arch runtime frame/evm    # only these
orbinum-arch --root ../node       # another repository
```

The last line says how it went (`arch: no violations`, or
`arch: 12 violations in 7 files`). The exit code is 0 with no violation, 1 with
any, and 2 when it could not check: wrong arguments, a config it refuses, a file
it cannot read.

### From code

```rust
use orbinum_arch::{check::check_workspace, config::load_config};

let violations = check_workspace(root, &load_config(root)?)?;
```

## Development

```sh
bash scripts/check.sh    # format, Clippy, tests, and the rules over this repository
```

## Releasing

A release is a version bump merged to `main`, then tagged:

1. Set `version` in `Cargo.toml`, and rename `## [Unreleased]` in `CHANGELOG.md`
   to `## [X.Y.Z] - YYYY-MM-DD` in the same commit.
2. Merge to `main`.
3. When CI passes on `main`, a maintainer tags that commit:

   ```sh
   git checkout main && git pull
   git tag -s vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

The tag starts `release.yml`. It checks that the tag is the version in `Cargo.toml`, is on
`main`, passed CI there and has its CHANGELOG section; then it creates the GitHub
release from that section and publishes to crates.io.

Only maintainers can create tags, and a `v*` tag can never be moved or deleted: one
pushed by mistake is left behind, and the next release takes a new version. If it was
pushed before CI passed, use "Re-run all jobs" once CI is green.

Publishing needs the `CARGO_REGISTRY_TOKEN` secret in this repository.

## Layout

```
src/
  source    the repository's crates and files, as the rules read them
  config    arch.toml, read and filled in
  rules     one rule per file
  check     every rule over a crate, and over a repository
  cli       the orbinum-arch command
tests/e2e   the binary over this repository
```

Licensed under the [Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE).
