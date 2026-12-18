use super::sorted_counts;

pub fn solve(input: &str) -> i64 {
    let count_pairs = sorted_counts(input);
    count_pairs[0].1 * count_pairs[1].1 * count_pairs[2].1
}
