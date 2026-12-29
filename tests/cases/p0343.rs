struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn mandatory_split() {
    assert_eq!(Solution::integer_break(2), 1);
    assert_eq!(Solution::integer_break(3), 2);
    assert_eq!(Solution::integer_break(4), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn remainders_and_largest_input() {
    assert_eq!(Solution::integer_break(5), 6);
    assert_eq!(Solution::integer_break(8), 18);
    assert_eq!(Solution::integer_break(10), 36);
    assert_eq!(Solution::integer_break(58), 1549681956);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn adjacent_remainders_around_large_multiples_of_three() {
    for (n, want) in [
        (6, 9),
        (7, 12),
        (9, 27),
        (11, 54),
        (12, 81),
        (54, 387_420_489),
        (55, 516_560_652),
        (56, 774_840_978),
        (57, 1_162_261_467),
    ] {
        assert_eq!(Solution::integer_break(n), want, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0343")]
fn all_allowed_totals_match_optimal_splits() {
    let mut best = [0; 59];
    for n in 2..=58 {
        // Fix one part. The remaining positive total can be kept or split again.
        best[n] = (1..n)
            .map(|part| part * (n - part).max(best[n - part]))
            .max()
            .unwrap();
        assert_eq!(Solution::integer_break(n as i32), best[n] as i32, "n={n}");
    }
}
