use itertools::Itertools;

use super::grid;

pub fn solve(input: &str) -> usize {
    let grid = grid(input);
    let height = grid.len();
    let width = grid.first().expect("input was empty").len();

    (0..height)
        .tuple_combinations()
        .flat_map(|(y1, y2)| {
            let side = y2 - y1;
            (0..width.saturating_sub(side))
                .cartesian_product(0..side)
                .map(move |(x1, rot)| {
                    (
                        (y1, x1 + rot),
                        (y1 + rot, x1 + side),
                        (y2, x1 + side - rot),
                        (y2 - rot, x1),
                    )
                })
        })
        .filter(|&((y1, x1), (y2, x2), (y3, x3), (y4, x4))| {
            grid[y1][x1] == b'#'
                && grid[y2][x2] == b'#'
                && grid[y3][x3] == b'#'
                && grid[y4][x4] == b'#'
        })
        .count()
}
