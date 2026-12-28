// 286. Walls and Gates (Medium)
// https://leetcode.com/problems/walls-and-gates/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// A nonempty rectangular grid uses -1 for walls, 0 for gates and i32::MAX for empty rooms.
// Replace each reachable empty room in place with its shortest number of horizontal or
// vertical moves to a gate. Leave unreachable rooms and all other cells unchanged.

#[allow(unused_variables, clippy::ptr_arg)]
#[cfg(not(feature = "reference"))]
impl Solution {
    pub fn walls_and_gates(rooms: &mut Vec<Vec<i32>>) {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0286.rs");

struct Solution;

const INF: i32 = i32::MAX;

fn check(input: &[&[i32]], want: &[&[i32]]) {
    let mut rooms = input.iter().map(|r| r.to_vec()).collect();
    Solution::walls_and_gates(&mut rooms);
    assert_eq!(rooms, want);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0286")]
fn nearest_of_many_gates() {
    check(
        &[
            &[INF, -1, 0, INF],
            &[INF, INF, INF, -1],
            &[INF, -1, INF, -1],
            &[0, -1, INF, INF],
        ],
        &[
            &[3, -1, 0, 1],
            &[2, 2, 1, -1],
            &[1, -1, 2, -1],
            &[0, -1, 3, 4],
        ],
    );
    check(&[&[0, INF, INF, INF, 0]], &[&[0, 1, 2, 1, 0]]);
    check(&[&[0, 0], &[0, INF]], &[&[0, 0], &[0, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0286")]
fn blocked_and_unreachable_rooms() {
    check(&[&[INF]], &[&[INF]]);
    check(&[&[-1]], &[&[-1]]);
    check(&[&[0, -1], &[-1, INF]], &[&[0, -1], &[-1, INF]]);
    check(&[&[INF], &[INF], &[0]], &[&[2], &[1], &[0]]);
}
