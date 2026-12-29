struct Solution;

#[track_caller]
fn check(s: String, allowed: Vec<&str>) {
    let answer = Solution::longest_palindrome(s);
    assert!(
        allowed.contains(&answer.as_str()),
        "got {answer:?}, expected one of {allowed:?}"
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn odd_and_even_lengths() {
    check("cbbd".to_owned(), vec!["bb"]);
    check("racecar".to_owned(), vec!["racecar"]);
    check("bananas".to_owned(), vec!["anana"]);
    check("abbaef".to_owned(), vec!["abba"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn ties_are_allowed() {
    check("babad".to_owned(), vec!["bab", "aba"]);
    check("ac".to_owned(), vec!["a", "c"]);
    check("Aa".to_owned(), vec!["A", "a"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn single_and_repeated() {
    check("8".to_owned(), vec!["8"]);
    check("zzzz".to_owned(), vec!["zzzz"]);
    check("21120".to_owned(), vec!["2112"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn distinct_palindromes_and_center_shifts() {
    check("aba1cdc".into(), vec!["aba", "cdc"]);
    check("abacddc".into(), vec!["cddc"]);
    check("1aa22aa1b".into(), vec!["1aa22aa1"]);
    check("aaaabaaaa".into(), vec!["aaaabaaaa"]);
    check("aBBaZ2112".into(), vec!["aBBa", "2112"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0005")]
fn all_short_binary_strings_accept_any_maximum() {
    for mask in 0..128 {
        let text: String = (0..7)
            .map(|i| if mask & (1 << i) == 0 { 'a' } else { 'b' })
            .collect();
        let answer = Solution::longest_palindrome(text.clone());
        assert!(
            text.contains(&answer) && answer.bytes().eq(answer.bytes().rev()),
            "{text} -> {answer}"
        );
        for len in answer.len() + 1..=text.len() {
            assert!(
                !text
                    .as_bytes()
                    .windows(len)
                    .any(|w| w.iter().eq(w.iter().rev())),
                "{text} -> {answer}"
            );
        }
    }
}
