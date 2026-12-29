struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn thin_boards_do_not_wrap_around() {
    check(&[&[1, 1, 1, 1, 1]], &[&[0, 1, 1, 1, 0]]);
    check(&[&[1], &[1], &[1], &[0]], &[&[0], &[1], &[0], &[0]]);
    check(&[&[1, 0, 1], &[0, 0, 0]], &[&[0, 0, 0], &[0, 0, 0]]);
    check(
        &[&[1, 0, 0], &[0, 1, 0], &[0, 0, 1]],
        &[&[0, 0, 0], &[0, 1, 0], &[0, 0, 0]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0289")]
fn all_three_by_three_generations_from_an_immutable_snapshot() {
    for mask in 0..512 {
        let old: Vec<Vec<_>> = (0..3)
            .map(|r| (0..3).map(|c| (mask >> (3 * r + c)) & 1).collect())
            .collect();
        let mut board = old.clone();
        Solution::game_of_life(&mut board);
        let mut expected = vec![vec![0; 3]; 3];
        for (r, row) in expected.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let live = (0..9)
                    .filter(|&p| {
                        let distance = r.abs_diff(p / 3).max(c.abs_diff(p % 3));
                        distance == 1 && old[p / 3][p % 3] == 1
                    })
                    .count();
                *cell = i32::from(live == 3 || (live == 2 && old[r][c] == 1));
            }
        }
        assert_eq!(board, expected, "input={old:?}");
    }
}
