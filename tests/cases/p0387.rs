struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn first_and_last() {
    assert_eq!(Solution::first_uniq_char("leetcode".to_owned()), 0);
    assert_eq!(Solution::first_uniq_char("loveleetcode".to_owned()), 2);
    assert_eq!(Solution::first_uniq_char("aabbz".to_owned()), 4);
    assert_eq!(Solution::first_uniq_char("x".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn repeats() {
    assert_eq!(Solution::first_uniq_char("aabb".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("aaa".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("abcabcde".to_owned()), 6);
}
