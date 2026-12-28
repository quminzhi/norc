struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn small_bounds() {
    assert_eq!(Solution::count_bits(0), vec![0]);
    assert_eq!(Solution::count_bits(1), vec![0, 1]);
    assert_eq!(Solution::count_bits(2), vec![0, 1, 1]);
    assert_eq!(Solution::count_bits(5), vec![0, 1, 1, 2, 1, 2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0338")]
fn bit_boundaries() {
    assert_eq!(Solution::count_bits(8), vec![0, 1, 1, 2, 1, 2, 2, 3, 1]);
    assert_eq!(
        Solution::count_bits(10),
        vec![0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2]
    );
}
