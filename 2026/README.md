# Advent of Code 2026 — Rust

Workspace layout mirroring 2025, on edition 2024.

- `rust-utils/` — shared crate `utils`: `Input` selector and generic parsers.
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

Each day's `src/lib.rs` chooses between two compile-time bundled files:

- `inputs/sample.txt` — the example from the puzzle statement (`Input::Sample`).
- `inputs/test.txt` — the full puzzle input (`Input::Test`).

## Running

```sh
cargo run -p day01 --bin part1
cargo run -p day02 --bin part2
cargo test --workspace
```
