struct Solution;

#[track_caller]
fn check(input: String, expected: &str) {
    let mut s: Vec<char> = input.chars().collect();
    Solution::reverse_string(&mut s);
    assert_eq!(s.into_iter().collect::<String>(), expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn odd_and_even_lengths() {
    check("hello".to_owned(), "olleh");
    check("rust".to_owned(), "tsur");
    check("Hannah".to_owned(), "hannaH");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn preserve_each_character() {
    check("x".to_owned(), "x");
    check("abba".to_owned(), "abba");
    check("a B!".to_owned(), "!B a");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn whitespace_and_delimiters_are_data() {
    for (input, expected) in [
        (" a", "a "),
        (" x  ", "  x "),
        ("012 34", "43 210"),
        ("[a]?!", "!?]a["),
        ("AaBb!!", "!!bBaA"),
    ] {
        check(input.to_owned(), expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0344")]
fn printable_ascii_and_off_center_swaps() {
    for n in [2, 3, 4, 5, 94, 95, 96, 999, 100_000] {
        let mut chars: Vec<_> = (' '..='~').cycle().take(n).collect();
        let expected: Vec<_> = chars.iter().rev().copied().collect();
        Solution::reverse_string(&mut chars);
        assert_eq!(chars.len(), n);
        for (i, (a, b)) in chars.iter().zip(expected).enumerate() {
            assert_eq!(*a, b, "length {n}, position {i}");
        }
    }
}
