struct Solution;

#[track_caller]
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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn zeroes_and_subtraction_change_the_sign_of_a_group() {
    check("0".into(), vec![0]);
    check("99-99*0".into(), vec![0, 99]);
    check("0-2-3".into(), vec![-5, 1]);
    check("12-3+4".into(), vec![5, 13]);
    check("10-2*3+4".into(), vec![-4, 0, 8, 28, 56]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0241")]
fn all_additions_have_catalan_multiplicity() {
    // C_(n-1) binary trees for n operands, all with the same sum.
    for (n, ways) in [
        (4, 5),
        (5, 14),
        (6, 42),
        (7, 132),
        (8, 429),
        (9, 1430),
        (10, 4862),
    ] {
        check(vec!["1"; n].join("+"), vec![n as i32; ways]);
    }
}
