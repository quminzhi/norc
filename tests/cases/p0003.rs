struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn contiguous_substrings() {
    assert_eq!(
        Solution::length_of_longest_substring("abcabcbb".to_owned()),
        3
    );
    assert_eq!(Solution::length_of_longest_substring("bbbbb".to_owned()), 1);
    assert_eq!(
        Solution::length_of_longest_substring("pwwkew".to_owned()),
        3
    );
    assert_eq!(Solution::length_of_longest_substring("dvdf".to_owned()), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn overlapping_repeats() {
    assert_eq!(Solution::length_of_longest_substring("abba".to_owned()), 2);
    assert_eq!(
        Solution::length_of_longest_substring("tmmzuxt".to_owned()),
        5
    );
    assert_eq!(
        Solution::length_of_longest_substring("abcadbea".to_owned()),
        5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn empty_and_nonletters() {
    assert_eq!(Solution::length_of_longest_substring("".to_owned()), 0);
    assert_eq!(Solution::length_of_longest_substring(" ".to_owned()), 1);
    assert_eq!(
        Solution::length_of_longest_substring("aA1 ?a".to_owned()),
        5
    );
    assert_eq!(Solution::length_of_longest_substring("  ".to_owned()), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn compare_short_windows_to_direct_duplicate_checks() {
    for mut code in 0..3_usize.pow(6) {
        let text: String = (0..6)
            .map(|_| {
                let c = ['a', 'A', ' '][code % 3];
                code /= 3;
                c
            })
            .collect();
        let best = (1..=3)
            .rev()
            .find(|&size| {
                text.as_bytes()
                    .windows(size)
                    .any(|w| w.iter().enumerate().all(|(i, b)| !w[..i].contains(b)))
            })
            .unwrap();
        assert_eq!(
            Solution::length_of_longest_substring(text.clone()),
            best as i32,
            "{text:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0003")]
fn printable_alphabet_and_long_runs() {
    let alphabet: String = (' '..='~').collect();
    assert_eq!(
        Solution::length_of_longest_substring(alphabet.repeat(2)),
        95
    );
    assert_eq!(
        Solution::length_of_longest_substring(format!("{}{}", " ".repeat(49_905), alphabet)),
        95
    );
    assert_eq!(Solution::length_of_longest_substring("t".repeat(50_000)), 1);
}
