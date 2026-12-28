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
