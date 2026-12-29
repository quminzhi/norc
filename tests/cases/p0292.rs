struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn inside_one_round() {
    assert!(Solution::can_win_nim(1));
    assert!(Solution::can_win_nim(2));
    assert!(Solution::can_win_nim(3));
    assert!(!Solution::can_win_nim(4));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn larger_games() {
    assert!(Solution::can_win_nim(5));
    assert!(!Solution::can_win_nim(8));
    assert!(!Solution::can_win_nim(12));
    assert!(Solution::can_win_nim(2147483647));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn small_piles_match_optimal_moves() {
    let mut winning = [false; 129];
    for n in 1_usize..winning.len() {
        winning[n] = winning[n.saturating_sub(3)..n].contains(&false);
        assert_eq!(Solution::can_win_nim(n as i32), winning[n], "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0292")]
fn large_multiples_of_four_and_their_neighbors() {
    for n in [1024, 1_000_000_000, i32::MAX - 3] {
        assert!(!Solution::can_win_nim(n));
        assert!(Solution::can_win_nim(n - 1));
        assert!(Solution::can_win_nim(n + 1));
        assert!(Solution::can_win_nim(n + 2));
    }
}
