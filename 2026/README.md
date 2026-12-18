# Advent of Code 2026 — Rust

One package on edition 2024. Each day is a binary whose parts are modules.

- `src/lib.rs` — shared crate `utils`: argument parsing, the `inputs!` macro that bundles a day's files, `run`, and generic parsers.
- `src/bin/dayNN/` — one binary per day:
  - `main.rs` bundles the inputs, holds code shared by both parts, and calls `utils::run`.
  - `part1.rs`, `part2.rs` each expose `pub fn solve(input: &str)` returning any `Display` type. Shared items in `main.rs` are reached with `use super::...`.
  - `inputs/sample.txt` — the example from the puzzle statement.
  - `inputs/test.txt` — the full puzzle input.
- `template/` — starting point for a new day. Nothing in it names the day, so it is copied unchanged.

## Adding a day

```sh
make day           # next day after the highest existing dayNN
make day DAY=7     # a specific day, creates src/bin/day07
```

`make day` only runs `cp -r template src/bin/dayNN`; cargo discovers `src/bin/*/main.rs` on its own.

## Running

Without a part number both parts run; the input defaults to `--test`:

```sh
cargo run --bin day01                  # both parts, inputs/test.txt
cargo run --bin day01 -- 1 --sample    # part 1 on inputs/sample.txt
cargo run --bin day02 -- 2             # part 2 on inputs/test.txt
cargo test
```
