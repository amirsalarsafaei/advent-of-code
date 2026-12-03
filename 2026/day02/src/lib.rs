use utils::Input;

const SAMPLE: &str = include_str!("../inputs/sample.txt");
const TEST: &str = include_str!("../inputs/test.txt");
pub const WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn input(kind: Input) -> &'static str {
    match kind {
        Input::Sample => SAMPLE,
        Input::Test => TEST,
    }
}

pub fn calc_robot_distance(input: String) -> usize {
    let mut idx = 0;
    let mut ans: usize = 0;
    input.chars().for_each(|inst| {
        while WAYPOINTS[(idx + 1) % WAYPOINTS.len()] != inst {
            idx = (idx + 1) % WAYPOINTS.len();
            ans += 1;
        }
        idx += 1;
        ans += 1;
    });
    ans
}

pub fn get_waypoint_idx(ch: char) -> Option<usize> {
    WAYPOINTS.iter().position(|&wayp| wayp == ch)
}
