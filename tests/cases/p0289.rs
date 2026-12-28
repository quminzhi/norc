struct Solution;

fn check(input: &[&[i32]], want: &[&[i32]]) {
    let mut board = input.iter().map(|r| r.to_vec()).collect();
    Solution::game_of_life(&mut board);
    assert_eq!(board, want);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn updates_are_simultaneous() {
    check(
        &[&[0, 1, 0], &[0, 0, 1], &[1, 1, 1], &[0, 0, 0]],
        &[&[0, 0, 0], &[1, 0, 1], &[0, 1, 1], &[0, 1, 0]],
    );
    check(
        &[&[0, 0, 0], &[1, 1, 1], &[0, 0, 0]],
        &[&[0, 1, 0], &[0, 1, 0], &[0, 1, 0]],
    );
    check(&[&[1, 1], &[1, 0]], &[&[1, 1], &[1, 1]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn isolation_stability_and_overcrowding() {
    check(&[&[1]], &[&[0]]);
    check(&[&[0, 0]], &[&[0, 0]]);
    check(&[&[1, 1], &[1, 1]], &[&[1, 1], &[1, 1]]);
    check(
        &[&[1, 1, 1], &[1, 1, 1], &[1, 1, 1]],
        &[&[1, 0, 1], &[0, 0, 0], &[1, 0, 1]],
    );
}
