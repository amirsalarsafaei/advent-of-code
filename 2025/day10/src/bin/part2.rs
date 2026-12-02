use std::collections::HashMap;
use std::{cmp::min, process::exit};

use day10::{get_manual, InputType, Machine};

struct Solver {
    memoised_result: HashMap<Vec<u32>, Option<u64>>,
    buttons: Vec<Vec<usize>>,
}

impl Solver {
    fn new(machine: &Machine) -> Self {
        let mut buttons = machine.buttons.clone();
        buttons.sort_by_key(|button| button.len());
        buttons.reverse();

        Solver {
            memoised_result: HashMap::new(),
            buttons: buttons,
        }
    }

    fn solve(&mut self, joltage_requirements: Vec<u32>, min_res: Option<u64>) -> Option<u64> {
        if self.memoised_result.contains_key(&joltage_requirements) {
            return *self.memoised_result.get(&joltage_requirements).unwrap();
        }

        if joltage_requirements.iter().all(|&req| req == 0) {
            return Some(0);
        }

        let minimum_possible = joltage_requirements.iter().max();

        if min_res.is_some()
            && minimum_possible.is_some()
            && *minimum_possible.unwrap() as u64 > min_res.unwrap()
        {
            return None;
        }

        let mut min_res = None;

        for button in self.buttons.clone().iter() {
            let mut new_joltage_requiremnets = joltage_requirements.clone();
            let mut all_satisfied = true;
            for &index in button {
                if new_joltage_requiremnets[index] == 0 {
                    all_satisfied = false;
                    break;
                }
                new_joltage_requiremnets[index] -= 1;
            }
            if !all_satisfied {
                continue;
            }

            if let Some(res) = self.solve(new_joltage_requiremnets, min_res) {
                match min_res {
                    Some(current_min) => {
                        min_res = Some(min(current_min, res + 1));
                    }
                    None => {
                        min_res = Some(res + 1);
                    }
                }
            }
        }

        self.memoised_result
            .insert(joltage_requirements.clone(), min_res);
        min_res
    }
}

fn main() {
    let manual = get_manual(InputType::Test).expect("failed to get manual");

    let mut result = 0;

    for (i, machine) in manual.machines.iter().enumerate() {
        println!("Solving machine {}", i + 1);
        let mut solver = Solver::new(&machine);
        match solver.solve(machine.joltage_requirements.clone(), None) {
            None => {
                println!("No solution found for machine");
                exit(1);
            }
            Some(res) => {
                result += res;
            }
        }
    }

    println!("Result: {}", result);
}
