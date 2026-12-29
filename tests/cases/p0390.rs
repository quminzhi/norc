struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn small_counts() {
    assert_eq!(Solution::last_remaining(1), 1);
    assert_eq!(Solution::last_remaining(2), 2);
    assert_eq!(Solution::last_remaining(3), 2);
    assert_eq!(Solution::last_remaining(4), 2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn alternating_direction() {
    assert_eq!(Solution::last_remaining(6), 4);
    assert_eq!(Solution::last_remaining(8), 6);
    assert_eq!(Solution::last_remaining(9), 6);
    assert_eq!(Solution::last_remaining(24), 14);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn small_games_match_literal_elimination() {
    for n in 1..=256 {
        let mut line: Vec<_> = (1..=n).collect();
        while line.len() > 1 {
            // Keep alternate slots and face the other end for the next turn.
            line = line.into_iter().skip(1).step_by(2).rev().collect();
        }
        assert_eq!(Solution::last_remaining(n), line[0], "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0390")]
fn high_bit_boundaries_change_the_surviving_position() {
    for (n, expected) in [
        (1_048_575, 524_288),
        (1_048_576, 349_526),
        (1_048_577, 349_526),
        (536_870_912, 357_913_942),
        (999_999_999, 534_765_056),
        (1_000_000_000, 534_765_398),
    ] {
        assert_eq!(Solution::last_remaining(n), expected, "n={n}");
    }
}
