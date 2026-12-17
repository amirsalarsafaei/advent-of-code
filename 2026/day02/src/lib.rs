utils::inputs!();

pub const WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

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
