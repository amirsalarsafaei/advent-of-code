mod part1;
mod part2;

utils::inputs!();

const WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<(), utils::ArgError> {
    utils::run(input, part1::solve, part2::solve)
}

fn route(input: &str) -> &str {
    input.lines().last().expect("line doesnt exist")
}

fn get_waypoint_idx(ch: char) -> Option<usize> {
    WAYPOINTS.iter().position(|&wayp| wayp == ch)
}
