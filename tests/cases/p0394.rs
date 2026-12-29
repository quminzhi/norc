struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn adjacent_and_plain() {
    assert_eq!(Solution::decode_string("abc".to_owned()), "abc".to_owned());
    assert_eq!(
        Solution::decode_string("3[a]2[bc]".to_owned()),
        "aaabcbc".to_owned()
    );
    assert_eq!(
        Solution::decode_string("2[abc]3[cd]ef".to_owned()),
        "abcabccdcdcdef".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn nested_and_multidigit() {
    assert_eq!(
        Solution::decode_string("3[a2[c]]".to_owned()),
        "accaccacc".to_owned()
    );
    assert_eq!(
        Solution::decode_string("10[z]".to_owned()),
        "zzzzzzzzzz".to_owned()
    );
    assert_eq!(
        Solution::decode_string("ab2[c1[d]]e".to_owned()),
        "abcdcde".to_owned()
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn nested_groups_keep_their_own_counts_and_prefixes() {
    for (encoded, plain) in [
        ("1[z]1[x]", "zx"),
        ("a2[b2[c]d]e", "abccdbccde"),
        ("2[2[x]y3[z]]", "xxyzzzxxyzzz"),
        ("2[a2[b]]3[c]d", "abbabbcccd"),
        ("p1[1[1[r]]]q", "prq"),
    ] {
        assert_eq!(Solution::decode_string(encoded.into()), plain, "{encoded}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0394")]
fn three_digit_repeats_and_maximum_decoded_length() {
    for n in [9, 10, 99, 100, 101, 300] {
        assert_eq!(
            Solution::decode_string(format!("{n}[xy]2[z]")),
            format!("{}zz", "xy".repeat(n))
        );
    }
    let decoded = Solution::decode_string("200[250[ab]]".into());
    assert_eq!(decoded.len(), 100_000);
    let (pairs, remainder) = decoded.as_bytes().as_chunks::<2>();
    assert!(remainder.is_empty());
    assert!(pairs.iter().all(|pair| pair == b"ab"));
}
