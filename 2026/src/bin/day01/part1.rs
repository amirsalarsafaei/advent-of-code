use super::sorted_counts;

pub fn solve(input: &str) -> i64 {
    let count_pairs = sorted_counts(input);
    let pairs_len = count_pairs.len();
    count_pairs[pairs_len - 1].1 * count_pairs[pairs_len - 2].1 * count_pairs[pairs_len - 3].1
}
