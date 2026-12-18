use super::{WAYPOINTS, route};

pub fn solve(input: &str) -> usize {
    let mut idx = 0;
    let mut ans: usize = 0;
    route(input).chars().for_each(|inst| {
        while WAYPOINTS[(idx + 1) % WAYPOINTS.len()] != inst {
            idx = (idx + 1) % WAYPOINTS.len();
            ans += 1;
        }
        idx += 1;
        ans += 1;
    });
    ans
}
