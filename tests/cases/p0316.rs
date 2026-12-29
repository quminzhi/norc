struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn choices_need_future_occurrences() {
    assert_eq!(
        Solution::remove_duplicate_letters("bcabc".to_owned()),
        "abc".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("cbacdcbc".to_owned()),
        "acdb".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("bbcaac".to_owned()),
        "bac".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("cdadabcc".to_owned()),
        "adbc".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn no_optional_order() {
    assert_eq!(
        Solution::remove_duplicate_letters("z".to_owned()),
        "z".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("aaaa".to_owned()),
        "a".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("zyx".to_owned()),
        "zyx".to_owned()
    );
    assert_eq!(
        Solution::remove_duplicate_letters("abcabc".to_owned()),
        "abc".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn last_occurrences_block_smaller_letters() {
    for (input, expected) in [
        ("bbac", "bac"),
        ("abacb", "abc"),
        ("zazbz", "abz"),
        ("ecbacba", "eacb"),
        ("edebbed", "bed"),
        ("leetcode", "letcod"),
    ] {
        assert_eq!(
            Solution::remove_duplicate_letters(input.into()),
            expected,
            "{input}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0316")]
fn compare_against_all_subsequences_on_small_inputs() {
    for mut code in 0..3_usize.pow(5) {
        let mut input = [b'a'; 5];
        for b in &mut input {
            *b += (code % 3) as u8;
            code /= 3;
        }
        let mut letters = input.to_vec();
        letters.sort_unstable();
        letters.dedup();
        let best = (1..32)
            .filter_map(|mask| {
                let candidate: Vec<_> = (0..5)
                    .filter(|&i| mask & (1 << i) != 0)
                    .map(|i| input[i])
                    .collect();
                let mut sorted = candidate.clone();
                sorted.sort_unstable();
                (sorted == letters).then_some(candidate)
            })
            .min()
            .unwrap();
        let text = String::from_utf8(input.to_vec()).unwrap();
        assert_eq!(
            Solution::remove_duplicate_letters(text.clone()).as_bytes(),
            best,
            "{text}"
        );
    }
}
