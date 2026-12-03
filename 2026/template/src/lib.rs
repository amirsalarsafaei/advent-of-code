use utils::Input;

const SAMPLE: &str = include_str!("../inputs/sample.txt");
const TEST: &str = include_str!("../inputs/test.txt");

pub fn input(kind: Input) -> &'static str {
    match kind {
        Input::Sample => SAMPLE,
        Input::Test => TEST,
    }
}
