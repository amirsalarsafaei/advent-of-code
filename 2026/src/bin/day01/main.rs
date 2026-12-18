mod part1;
mod part2;

use std::collections::HashMap;

utils::inputs!();

fn main() -> Result<(), utils::ArgError> {
    utils::run(input, part1::solve, part2::solve)
}

/// Returns `(count, value)` pairs of the input numbers, sorted by count.
fn sorted_counts(input: &str) -> Vec<(i64, i64)> {
    let numbers: Vec<i64> = utils::parse_lines(input).expect("input is not a list of numbers");

    let mut counts: HashMap<i64, i64> = HashMap::new();
    for x in numbers {
        *counts.entry(x).or_default() += 1;
    }

    let mut count_pairs: Vec<(i64, i64)> = counts.into_iter().map(|(k, v)| (v, k)).collect();
    count_pairs.sort();
    count_pairs
}
