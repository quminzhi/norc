struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn sliding_window() {
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("eceba".to_owned(), 2),
        3
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aabbcc".to_owned(), 2),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("abaccc".to_owned(), 2),
        4
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn limits_and_multibyte_chars() {
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("x".to_owned(), 0),
        0
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aaaa".to_owned(), 1),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("rust".to_owned(), 7),
        4
    );
    assert_eq!(
        Solution::length_of_longest_substring_k_distinct("aééß".to_owned(), 2),
        3
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn window_counts_unicode_scalars_and_repeated_evictions() {
    for (input, k, want) in [
        ("🦀é🦀ézz", 2, 4),
        ("a🦀🦀🦀b", 1, 3),
        ("e\u{301}e\u{301}", 2, 4),
        ("ééé", 0, 0),
        ("abaccccccbb", 2, 8),
        ("aabacbebebe", 3, 7),
    ] {
        assert_eq!(
            Solution::length_of_longest_substring_k_distinct(input.into(), k),
            want,
            "{input}, k={k}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0340")]
fn all_short_windows_match_distinct_sets() {
    for mut code in 0..3_usize.pow(5) {
        let mut letters = ['a'; 5];
        for c in &mut letters {
            *c = ['a', 'b', 'é'][code % 3];
            code /= 3;
        }
        let text: String = letters.iter().collect();
        for k in 0..=3 {
            let best = (1..=5)
                .rev()
                .find(|&len| {
                    letters.windows(len).any(|part| {
                        part.iter().collect::<std::collections::BTreeSet<_>>().len() <= k
                    })
                })
                .unwrap_or(0);
            assert_eq!(
                Solution::length_of_longest_substring_k_distinct(text.clone(), k as i32),
                best as i32,
                "{text}, k={k}"
            );
        }
    }
}
