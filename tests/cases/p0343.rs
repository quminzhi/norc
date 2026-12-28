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
