struct Solution;

#[test]
fn example() {
    assert_eq!(Solution::sum(12, 5), 17);
}

#[test]
fn signs_and_inclusive_limits() {
    for (a, b, expected) in [
        (-100, -100, -200),
        (100, 100, 200),
        (-100, 100, 0),
        (0, 0, 0),
        (0, -7, -7),
        (-5, 3, -2),
        (3, -5, -2),
    ] {
        assert_eq!(Solution::sum(a, b), expected);
    }
}

#[test]
fn every_allowed_pair() {
    for a in -100..=100 {
        for b in -100..=100 {
            assert_eq!(Solution::sum(a, b), a + b, "{a} + {b}");
        }
    }
}
