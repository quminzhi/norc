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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn short_mixed_case_strings_match_direct_search() {
    for code in 0..3_usize.pow(6) {
        let s: String = (0..6)
            .map(|i| ['a', 'A', 'b'][code / 3_usize.pow(i) % 3])
            .collect();
        // With three possible letters a valid window must exclude at least one.
        let mut best = 0;
        for excluded in ['a', 'A', 'b'] {
            for run in s.split(excluded) {
                best = best.max(run.len());
            }
        }
        assert_eq!(
            Solution::length_of_longest_substring_two_distinct(s.clone()),
            best as i32,
            "{s}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0159")]
fn long_runs_cross_the_boundary() {
    let s = format!(
        "{}{}{}",
        "x".repeat(20_000),
        "Y".repeat(50_000),
        "z".repeat(30_000)
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct(s),
        80_000
    );
    assert_eq!(
        Solution::length_of_longest_substring_two_distinct("Xx".repeat(50_000)),
        100_000
    );
}
