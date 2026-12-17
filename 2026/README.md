# Advent of Code 2026 — Rust

Workspace layout mirroring 2025, on edition 2024.

- `rust-utils/` — shared crate `utils`: the `Input` selector, the `inputs!` macro that bundles a day's files, and generic parsers.
- `day01/` — one crate per day; `src/lib.rs` bundles the inputs, `src/bin/part{1,2}.rs` solve the parts.
- `template/` — starting point for a new day. It is excluded from the workspace.

## Adding a day

```sh
cp -r template day02
```

Then rename the package and update the bins' `use` line:

```toml
# day02/Cargo.toml
name = "day02"
version.workspace = true
edition.workspace = true

[dependencies]
utils.workspace = true
itertools.workspace = true
```

```rust
// day02/src/bin/part1.rs, part2.rs
use day02::input;
```

`day*` is a workspace glob, so the new crate is picked up automatically.

## Inputs

Each day's `src/lib.rs` starts with:

```rust
utils::inputs!();
```

The macro bundles two files next to the crate and defines `input(kind)`:

- `inputs/sample.txt` — the example from the puzzle statement (`Input::Sample`).
- `inputs/test.txt` — the full puzzle input (`Input::Test`).

## Running

The bin reads its input flag from the command line, defaulting to `--test`:

```sh
cargo run -p day01 --bin part1                 # inputs/test.txt
cargo run -p day01 --bin part1 -- --sample     # inputs/sample.txt
cargo run -p day02 --bin part2 -- --test       # explicit, same as default
cargo test --workspace
```
