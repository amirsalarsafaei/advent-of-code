use std::error::Error;

use template::input;
use utils::Input;

fn main() -> Result<(), Box<dyn Error>> {
    let answer = solve(input(Input::Sample));
    println!("part 2: {answer}");
    Ok(())
}

fn solve(input: &str) -> usize {
    input.lines().count()
}
