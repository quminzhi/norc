struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn interleaved_repetitions() {
    assert_eq!(Solution::single_number(vec![2, 2, 2, 1]), 1);
    assert_eq!(Solution::single_number(vec![4, 1, 2, 1, 2, 1, 2]), 4);
    assert_eq!(
        Solution::single_number(vec![3, -1, 0, 3, -1, 0, 3, -1, 0, 2]),
        2
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn zero_and_signs() {
    assert_eq!(Solution::single_number(vec![-7, 0, -7, 0, -7, 0, -5]), -5);
    assert_eq!(Solution::single_number(vec![-1, -1, -1, 0]), 0);
    assert_eq!(Solution::single_number(vec![0, 0, 0, -1]), -1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn single_and_extreme_values() {
    assert_eq!(Solution::single_number(vec![1]), 1);
    assert_eq!(
        Solution::single_number(vec![i32::MAX, i32::MAX, i32::MAX, i32::MIN]),
        i32::MIN
    );
    assert_eq!(
        Solution::single_number(vec![i32::MIN, i32::MIN, i32::MIN, i32::MAX]),
        i32::MAX
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn differing_sign_and_high_bits() {
    for x in [0, -1, 1 << 30, -(1 << 30), i32::MIN + 1, i32::MAX - 1] {
        let (a, b) = (i32::MIN, i32::MAX);
        assert_eq!(Solution::single_number(vec![a, b, x, b, a, a, b]), x);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0137")]
fn triples_spread_over_distant_positions() {
    for x in [-42, 0, -1, 10_000] {
        let mut v = Vec::new();
        v.extend(1..=9_999);
        v.push(x);
        v.extend((1..=9_999).rev());
        v.extend(1..=9_999);
        assert_eq!(Solution::single_number(v), x);
    }
}
