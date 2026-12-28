struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn different_centers() {
    let mut items = Solution::generate_palindromes("aabb".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abba".to_owned(), "baab".to_owned()]);
    let mut items = Solution::generate_palindromes("aabbc".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["abcba".to_owned(), "bacab".to_owned()]);
    let mut items = Solution::generate_palindromes("aac".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["aca".to_owned()]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0267")]
fn impossible_and_identical() {
    let mut items = Solution::generate_palindromes("abc".to_owned());
    items.sort_unstable();
    assert_eq!(items, Vec::<String>::new());
    let mut items = Solution::generate_palindromes("zzzz".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["zzzz".to_owned()]);
    let mut items = Solution::generate_palindromes("a".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["a".to_owned()]);
    let mut items = Solution::generate_palindromes("aaaabb".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "aabbaa".to_owned(),
            "abaaba".to_owned(),
            "baaaab".to_owned()
        ]
    );
}
