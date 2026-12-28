struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn different_widths() {
    assert_eq!(Solution::largest_number(vec![10, 2]), "210");
    assert_eq!(Solution::largest_number(vec![3, 30, 34, 5, 9]), "9534330");
    assert_eq!(
        Solution::largest_number(vec![0, 12, 1000000000]),
        "1210000000000"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn shared_prefixes_and_repeats() {
    assert_eq!(Solution::largest_number(vec![121, 12]), "12121");
    assert_eq!(Solution::largest_number(vec![8308, 830]), "8308830");
    assert_eq!(Solution::largest_number(vec![12, 1212, 12]), "12121212");
    assert_eq!(Solution::largest_number(vec![9; 100]), "9".repeat(100));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0179")]
fn canonical_zero() {
    assert_eq!(Solution::largest_number(vec![0]), "0");
    assert_eq!(Solution::largest_number(vec![0, 0, 0]), "0");
    assert_eq!(Solution::largest_number(vec![0, 0, 1]), "100");
}
