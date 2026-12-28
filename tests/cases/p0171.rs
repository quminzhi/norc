struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn single_letters() {
    assert_eq!(Solution::title_to_number("A".into()), 1);
    assert_eq!(Solution::title_to_number("B".into()), 2);
    assert_eq!(Solution::title_to_number("Y".into()), 25);
    assert_eq!(Solution::title_to_number("Z".into()), 26);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn rollovers() {
    assert_eq!(Solution::title_to_number("AA".into()), 27);
    assert_eq!(Solution::title_to_number("AB".into()), 28);
    assert_eq!(Solution::title_to_number("AZ".into()), 52);
    assert_eq!(Solution::title_to_number("BA".into()), 53);
    assert_eq!(Solution::title_to_number("ZY".into()), 701);
    assert_eq!(Solution::title_to_number("ZZ".into()), 702);
    assert_eq!(Solution::title_to_number("AAA".into()), 703);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0171")]
fn longer_titles() {
    assert_eq!(Solution::title_to_number("ZZZ".into()), 18278);
    assert_eq!(Solution::title_to_number("AAAA".into()), 18279);
    assert_eq!(Solution::title_to_number("FXSHRXW".into()), i32::MAX);
}
