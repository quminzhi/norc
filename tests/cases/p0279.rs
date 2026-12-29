struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn squares_and_repetitions() {
    assert_eq!(Solution::num_squares(1), 1);
    assert_eq!(Solution::num_squares(4), 1);
    assert_eq!(Solution::num_squares(12), 3);
    assert_eq!(Solution::num_squares(13), 2);
    assert_eq!(Solution::num_squares(10000), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn up_to_four_terms() {
    assert_eq!(Solution::num_squares(2), 2);
    assert_eq!(Solution::num_squares(3), 3);
    assert_eq!(Solution::num_squares(7), 4);
    assert_eq!(Solution::num_squares(23), 4);
    assert_eq!(Solution::num_squares(28), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn greedy_largest_square_is_not_always_best() {
    for (n, want) in [
        (18, 2),
        (32, 2),
        (43, 3),
        (48, 3),
        (98, 2),
        (112, 4),
        (9999, 4),
    ] {
        assert_eq!(Solution::num_squares(n), want, "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0279")]
fn sums_of_up_to_four_small_squares() {
    let mut best = [5; 101];
    // Zero pads shorter decompositions without contributing a term.
    for a in 0..=10 {
        for b in 0..=a {
            for c in 0..=b {
                for d in 0..=c {
                    let sum = a * a + b * b + c * c + d * d;
                    if sum <= 100 {
                        let terms = [a, b, c, d].iter().filter(|&&x| x != 0).count() as i32;
                        best[sum] = best[sum].min(terms);
                    }
                }
            }
        }
    }
    for (n, &expected) in best.iter().enumerate().skip(1) {
        assert_eq!(Solution::num_squares(n as i32), expected, "n={n}");
    }
}
