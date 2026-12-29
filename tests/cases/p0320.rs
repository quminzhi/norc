struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn short_words() {
    let mut items = Solution::generate_abbreviations("a".to_owned());
    items.sort_unstable();
    assert_eq!(items, vec!["1".to_owned(), "a".to_owned()]);
    let mut items = Solution::generate_abbreviations("ab".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1b".to_owned(),
            "2".to_owned(),
            "a1".to_owned(),
            "ab".to_owned()
        ]
    );
    let mut items = Solution::generate_abbreviations("aaa".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1a1".to_owned(),
            "1aa".to_owned(),
            "2a".to_owned(),
            "3".to_owned(),
            "a1a".to_owned(),
            "a2".to_owned(),
            "aa1".to_owned(),
            "aaa".to_owned()
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn separated_or_merged_runs() {
    let mut items = Solution::generate_abbreviations("abc".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1b1".to_owned(),
            "1bc".to_owned(),
            "2c".to_owned(),
            "3".to_owned(),
            "a1c".to_owned(),
            "a2".to_owned(),
            "ab1".to_owned(),
            "abc".to_owned()
        ]
    );
    let mut items = Solution::generate_abbreviations("word".to_owned());
    items.sort_unstable();
    assert_eq!(
        items,
        vec![
            "1o1d".to_owned(),
            "1o2".to_owned(),
            "1or1".to_owned(),
            "1ord".to_owned(),
            "2r1".to_owned(),
            "2rd".to_owned(),
            "3d".to_owned(),
            "4".to_owned(),
            "w1r1".to_owned(),
            "w1rd".to_owned(),
            "w2d".to_owned(),
            "w3".to_owned(),
            "wo1d".to_owned(),
            "wo2".to_owned(),
            "wor1".to_owned(),
            "word".to_owned()
        ]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn multi_digit_run_lengths() {
    let all = Solution::generate_abbreviations("abcdefghijk".into());
    let unique: std::collections::HashSet<_> = all.iter().map(String::as_str).collect();
    assert_eq!(all.len(), 1 << 11);
    assert_eq!(all.len(), unique.len());
    for x in ["11", "10k", "a10", "5f5", "abcdefghijk"] {
        assert!(unique.contains(x));
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn decode_every_abbreviation_back_to_its_retained_positions() {
    for word in ["abab", "zzzzz", "rustacean", "abcdefghij", "abcdeabcdeab"] {
        let mut seen = std::collections::BTreeSet::new();
        for text in Solution::generate_abbreviations(word.into()) {
            let mut pos = 0;
            let mut kept = Vec::new();
            let mut bytes = text.bytes().peekable();
            while let Some(c) = bytes.next() {
                if c.is_ascii_digit() {
                    assert_ne!(c, b'0', "{text}");
                    let mut count = (c - b'0') as usize;
                    while let Some(d) = bytes.next_if(u8::is_ascii_digit) {
                        count = count * 10 + (d - b'0') as usize;
                    }
                    pos += count;
                } else {
                    assert_eq!(word.as_bytes().get(pos), Some(&c), "{text}");
                    kept.push(pos);
                    pos += 1;
                }
            }
            assert_eq!(pos, word.len(), "{text}");
            assert!(seen.insert(kept), "duplicate abbreviation: {text}");
        }
        assert_eq!(seen.len(), 1 << word.len());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0320")]
fn maximum_length_repeated_letters() {
    let all = Solution::generate_abbreviations("a".repeat(15));
    assert_eq!(all.len(), 1 << 15);
    let unique: std::collections::HashSet<_> = all.iter().map(String::as_str).collect();
    assert_eq!(unique.len(), all.len());
    for text in ["15", "a14", "14a", "2a12", "10a4", "1a1a1a1a1a1a1a1"] {
        assert!(unique.contains(text), "{text}");
    }
}
