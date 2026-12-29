struct Solution;

#[track_caller]
fn check(digits: String, mut expected: Vec<&str>) {
    let mut words = Solution::letter_combinations(digits);
    words.sort_unstable();
    expected.sort_unstable();
    assert_eq!(words, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn single_keys() {
    check("2".to_owned(), vec!["a", "b", "c"]);
    check("7".to_owned(), vec!["p", "q", "r", "s"]);
    check("9".to_owned(), vec!["w", "x", "y", "z"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn ordered_digits_and_repetition() {
    check(
        "23".to_owned(),
        vec!["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"],
    );
    check(
        "92".to_owned(),
        vec![
            "wa", "wb", "wc", "xa", "xb", "xc", "ya", "yb", "yc", "za", "zb", "zc",
        ],
    );
    check(
        "44".to_owned(),
        vec!["gg", "gh", "gi", "hg", "hh", "hi", "ig", "ih", "ii"],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn four_keys_cover_all_choices() {
    let words = Solution::letter_combinations("5678".to_owned());
    assert_eq!(words.len(), 3 * 3 * 4 * 3);
    let keys = ["jkl", "mno", "pqrs", "tuv"];
    for word in &words {
        assert_eq!(word.chars().count(), keys.len());
        assert!(word
            .chars()
            .zip(keys)
            .all(|(c, letters)| letters.contains(c)));
    }
    let distinct: std::collections::HashSet<_> = words.iter().collect();
    assert_eq!(distinct.len(), words.len());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn every_remaining_key_on_its_own() {
    check("3".into(), vec!["d", "e", "f"]);
    check("4".into(), vec!["g", "h", "i"]);
    check("5".into(), vec!["j", "k", "l"]);
    check("6".into(), vec!["m", "n", "o"]);
    check("8".into(), vec!["t", "u", "v"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0017")]
fn repeated_four_way_keys_produce_every_ordered_word() {
    for digits in ["77", "979", "7777", "7979", "9999"] {
        let words = Solution::letter_combinations(digits.into());
        let count = 4_usize.pow(digits.len() as u32);
        assert_eq!(words.len(), count);
        let mut distinct = std::collections::HashSet::new();
        for word in &words {
            assert!(distinct.insert(word));
            assert_eq!(word.len(), digits.len());
            for (key, letter) in digits.bytes().zip(word.bytes()) {
                let valid = if key == b'7' { b"pqrs" } else { b"wxyz" };
                assert!(valid.contains(&letter), "{digits} -> {word}");
            }
        }
    }
}
