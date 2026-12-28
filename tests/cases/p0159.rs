struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn longest_region_can_be_internal() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("eceba".into()),
        3
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("ccaabbb".into()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("xabbaay".into()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abaccc".into()),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn one_or_two_distinct_letters() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("a".into()),
        1
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aaaa".into()),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aBaBaB".into()),
        6
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn case_and_repeated_boundaries() {
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("aABa".into()),
        2
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abcabcabc".into()),
        2
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("abacccbb".into()),
        5
    );
}
