mod part1;
mod part2;

utils::inputs!();

fn main() -> Result<(), utils::ArgError> {
    utils::run(input, part1::solve, part2::solve)
}

fn grid(input: &str) -> Vec<&[u8]> {
    input.lines().map(str::as_bytes).collect()
}
