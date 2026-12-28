struct Solution;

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
