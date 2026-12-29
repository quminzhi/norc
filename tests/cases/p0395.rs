struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn split_or_keep() {
    assert_eq!(Solution::longest_substring("aaabb".to_owned(), 3), 3);
    assert_eq!(Solution::longest_substring("ababbc".to_owned(), 2), 5);
    assert_eq!(Solution::longest_substring("abcabc".to_owned(), 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn bounds() {
    assert_eq!(Solution::longest_substring("a".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("xyz".to_owned(), 1), 3);
    assert_eq!(Solution::longest_substring("abacb".to_owned(), 2), 0);
    assert_eq!(Solution::longest_substring("baaabcbcccc".to_owned(), 3), 11);
    assert_eq!(Solution::longest_substring("baaabcccc".to_owned(), 3), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn repeated_split_points_and_a_qualifying_suffix() {
    for (s, k, expected) in [
        ("aaaabaaaac", 4, 4),
        ("xxaabbbyazzzzz", 3, 5),
        ("abcbbbccc", 3, 8),
        ("aaabaaacaa", 4, 0),
        ("abcd", 5, 0),
        ("aaabbbbaaac", 3, 10),
    ] {
        assert_eq!(
            Solution::longest_substring(s.into(), k),
            expected,
            "{s}, k={k}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0395")]
fn all_six_letter_ternary_strings_against_direct_counting() {
    for mut code in 0..3_usize.pow(6) {
        let s: String = (0..6)
            .map(|_| {
                let ch = ['a', 'b', 'c'][code % 3];
                code /= 3;
                ch
            })
            .collect();
        for k in 2..=4 {
            let mut best = 0;
            for start in 0..s.len() {
                let mut freq = [0; 3];
                for (i, c) in s[start..].bytes().enumerate() {
                    freq[(c - b'a') as usize] += 1;
                    if freq.iter().all(|&n| n == 0 || n >= k) {
                        best = best.max(i + 1);
                    }
                }
            }
            assert_eq!(
                Solution::longest_substring(s.clone(), k),
                best as i32,
                "{s}, k={k}"
            );
        }
    }
}
