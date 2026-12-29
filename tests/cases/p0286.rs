struct Solution;

const INF: i32 = i32::MAX;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0286")]
fn detours_isolated_chambers_and_sealed_gates() {
    check(
        &[&[0, -1, INF], &[INF, -1, INF], &[INF, INF, INF]],
        &[&[0, -1, 6], &[1, -1, 5], &[2, 3, 4]],
    );
    check(
        &[&[INF, 0, -1, INF], &[INF, -1, -1, INF]],
        &[&[1, 0, -1, INF], &[2, -1, -1, INF]],
    );
    check(
        &[&[-1, INF, INF], &[INF, INF, -1]],
        &[&[-1, INF, INF], &[INF, INF, -1]],
    );
    check(
        &[&[0, -1, INF, 0, INF, -1, INF]],
        &[&[0, -1, 1, 0, 1, -1, INF]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0286")]
fn two_gates_on_open_rectangles() {
    for gate in 1_usize..15 {
        let mut rooms = vec![vec![INF; 5]; 3];
        rooms[0][0] = 0;
        rooms[gate / 5][gate % 5] = 0;
        Solution::walls_and_gates(&mut rooms);
        for (r, row) in rooms.iter().enumerate() {
            for (c, &distance) in row.iter().enumerate() {
                let nearest = (r + c).min(r.abs_diff(gate / 5) + c.abs_diff(gate % 5));
                assert_eq!(distance, nearest as i32, "gate={gate}, room=({r},{c})");
            }
        }
    }
}
