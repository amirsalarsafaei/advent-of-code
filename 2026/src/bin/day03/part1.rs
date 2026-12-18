use itertools::Itertools;

use super::grid;

pub fn solve(input: &str) -> usize {
    let grid = grid(input);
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
