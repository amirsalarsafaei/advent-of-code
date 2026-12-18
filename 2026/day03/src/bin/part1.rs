use std::error::Error;

use day03::input;
use itertools::Itertools;
use utils::Input;

fn main() -> Result<(), Box<dyn Error>> {
    let raw = input(Input::from_args()?);
    let grid: Vec<&[u8]> = raw.lines().map(str::as_bytes).collect();

    println!("part 1: {}", solve(&grid));
    Ok(())
}

fn solve(grid: &[&[u8]]) -> usize {
    let height = grid.len();
    let width = grid.first().expect("input was empty").len();

    (0..height)
        .tuple_combinations()
        .flat_map(|(r1, r2)| {
            let side = r2 - r1;
            (0..width.saturating_sub(side)).map(move |c1| (r1, r2, c1, c1 + side))
        })
        .filter(|&(r1, r2, c1, c2)| {
            grid[r1][c1] == b'#'
                && grid[r2][c1] == b'#'
                && grid[r1][c2] == b'#'
                && grid[r2][c2] == b'#'
        })
        .count()
}
