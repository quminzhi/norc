struct Solution;

fn check(expression: String, mut expected: Vec<i32>) {
    let mut actual = Solution::diff_ways_to_compute(expression);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn different_groupings() {
    check("2-1-1".to_owned(), vec![0, 2]);
    check("2*3-4*5".to_owned(), vec![-34, -14, -10, -10, 10]);
    check("1+2+3".to_owned(), vec![6, 6]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn multiple_digits() {
    check("11".to_owned(), vec![11]);
    check("10*2+3".to_owned(), vec![23, 50]);
    check("0-12".to_owned(), vec![-12]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn large_intermediate_products() {
    // All 42 groupings evaluate to zero, even those that first compute 99^5.
    check("99*99*99*99*99*0".to_owned(), vec![0; 42]);
}
