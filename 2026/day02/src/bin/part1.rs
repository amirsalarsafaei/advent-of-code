use std::error::Error;

use day02::{calc_robot_distance, input};
use utils::{Input, WAYPOINTS, calc_robot_distance};

fn main() -> Result<(), Box<dyn Error>> {
    let answer = solve(
        input(Input::Test)
            .lines()
            .last()
            .expect("line doesnt exist"),
    );
    println!("part 1: {answer}");
    Ok(())
}

fn solve(input: &str) -> usize {
    calc_robot_distance(input.to_string())
}
