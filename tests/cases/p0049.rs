struct Solution;

#[track_caller]
fn check(words: Vec<String>, expected: Vec<Vec<&str>>) {
    let mut actual = Solution::group_anagrams(words);
    let mut expected: Vec<Vec<String>> = expected
        .into_iter()
        .map(|group| group.into_iter().map(str::to_owned).collect())
        .collect();
    for group in actual.iter_mut().chain(expected.iter_mut()) {
        group.sort_unstable();
    }
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn several_groups() {
    check(
        vec![
            "eat".to_owned(),
            "tea".to_owned(),
            "tan".to_owned(),
            "ate".to_owned(),
            "nat".to_owned(),
            "bat".to_owned(),
        ],
        vec![vec!["bat"], vec!["tan", "nat"], vec!["eat", "tea", "ate"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn singleton_and_empty_strings() {
    check(vec!["".to_owned()], vec![vec![""]]);
    check(vec!["z".to_owned()], vec![vec!["z"]]);
    check(
        vec!["".to_owned(), "a".to_owned(), "".to_owned()],
        vec![vec!["", ""], vec!["a"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn multiplicity_matters() {
    check(
        vec![
            "ab".to_owned(),
            "ab".to_owned(),
            "ba".to_owned(),
            "aa".to_owned(),
            "abb".to_owned(),
            "bba".to_owned(),
        ],
        vec![vec!["ab", "ba", "ab"], vec!["aa"], vec!["abb", "bba"]],
    );
    check(
        vec!["a".to_owned(), "aa".to_owned(), "aaa".to_owned()],
        vec![vec!["a"], vec!["aa"], vec!["aaa"]],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn collisions_by_length_character_sum_or_letter_set() {
    for groups in [
        vec![vec!["ad", "da"], vec!["bc", "cb"]],
        vec![vec!["aab", "baa"], vec!["abb", "bab"]],
        vec![vec!["", ""], vec!["z", "z"], vec!["zz"], vec!["zzzz"]],
        vec![vec!["az", "za", "az"], vec!["by", "yb"], vec!["cx", "xc"]],
        vec![vec!["abc", "bca", "cab"], vec!["aabbcc"], vec!["ab", "ba"]],
    ] {
        let input = groups
            .iter()
            .flatten()
            .rev()
            .map(|&s| s.to_owned())
            .collect();
        check(input, groups);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0049")]
fn counts_must_have_unambiguous_boundaries() {
    // A delimiter-free key would encode both (11, 1) and (1, 11) as "111".
    for n in [11, 22, 33] {
        let single = n / 11;
        let left = "a".repeat(n) + &"b".repeat(single);
        let right = "a".repeat(single) + &"b".repeat(n);
        let reverse: String = left.chars().rev().collect();
        check(
            vec![left.clone(), right.clone(), reverse.clone()],
            vec![vec![&left, &reverse], vec![&right]],
        );
    }
}
