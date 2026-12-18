use super::{WAYPOINTS, get_waypoint_idx, route};

pub fn solve(input: &str) -> i32 {
    let mut counts: [i32; WAYPOINTS.len()] = [0; WAYPOINTS.len()];
    route(input)
        .chars()
        .for_each(|ch| counts[get_waypoint_idx(ch).expect("unexpected char in input")] += 1);

    std::iter::once((0, &counts[0]))
        .chain(counts.iter().enumerate().skip(1).rev())
        .fold((0i32, 0i32), |(ans, cur), (waypidx, waypcnt)| {
            if *waypcnt == 0 {
                return (ans, cur);
            }
            (
                ans + get_distance(cur, waypidx as i32) + (*waypcnt - 1) * 6,
                waypidx as i32,
            )
        })
        .0
}

fn get_distance(cur: i32, wayp: i32) -> i32 {
    if cur < wayp {
        return wayp - cur;
    }

    6 - (cur - wayp)
}
