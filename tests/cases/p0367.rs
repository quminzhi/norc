struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn squares() {
    assert!(Solution::is_perfect_square(1));
    assert!(Solution::is_perfect_square(16));
    assert!(Solution::is_perfect_square(81));
    assert!(Solution::is_perfect_square(2147395600));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn near_misses() {
    assert!(!Solution::is_perfect_square(2));
    assert!(!Solution::is_perfect_square(14));
    assert!(!Solution::is_perfect_square(80));
    assert!(!Solution::is_perfect_square(2147395601));
    assert!(!Solution::is_perfect_square(i32::MAX));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn consecutive_inputs_and_exact_integer_products() {
    let squares: std::collections::HashSet<_> = (1..=100).map(|x| x * x).collect();
    for n in 1..=10_000 {
        assert_eq!(
            Solution::is_perfect_square(n),
            squares.contains(&n),
            "n={n}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0367")]
fn adjacent_integers_at_floating_point_precision_limits() {
    for root in [4096, 4097, 10_001, 32_768, 46_339] {
        let square = root * root;
        for delta in -1..=1 {
            assert_eq!(
                Solution::is_perfect_square(square + delta),
                delta == 0,
                "{square} + {delta}"
            );
        }
    }
}
