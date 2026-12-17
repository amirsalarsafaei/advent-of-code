use std::{collections::HashMap, error::Error};

use day01::input;
use utils::Input;

fn main() -> Result<(), Box<dyn Error>> {
    let input_list = input(Input::from_args()?)
        .lines()
        .map(|line| line.parse::<i64>().map_err(|e| e.to_string()))
        .collect::<Result<Vec<i64>, String>>()
        .unwrap();

    let answer = solve(&input_list);
    println!("answer is: {}", answer);
    Ok(())
}

fn solve(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    input.iter().for_each(|x| {
        if let Some(count) = counts.get(&x) {
            counts.insert(*x, *count + 1);
        } else {
            counts.insert(*x, 1);
        }
    });

    let mut count_pairs = counts
        .iter()
        .map(|(k, v)| (*v, *k))
        .collect::<Vec<(i64, i64)>>();

    count_pairs.sort();
    let pairs_len = count_pairs.len();
    count_pairs[pairs_len - 1].1 * count_pairs[pairs_len - 2].1 * count_pairs[pairs_len - 3].1
}
