struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn first_and_last() {
    assert_eq!(Solution::first_uniq_char("leetcode".to_owned()), 0);
    assert_eq!(Solution::first_uniq_char("loveleetcode".to_owned()), 2);
    assert_eq!(Solution::first_uniq_char("aabbz".to_owned()), 4);
    assert_eq!(Solution::first_uniq_char("x".to_owned()), 0);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn repeats() {
    assert_eq!(Solution::first_uniq_char("aabb".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("aaa".to_owned()), -1);
    assert_eq!(Solution::first_uniq_char("abcabcde".to_owned()), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn first_in_input_order_not_alphabetical_order() {
    for (s, pos) in [
        ("za", 0),
        ("zzxa", 2),
        ("yabyybaq", 7),
        ("aabccbda", 6),
        ("ababzz", -1),
    ] {
        assert_eq!(Solution::first_uniq_char(s.into()), pos, "{s}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0387")]
fn one_unique_byte_in_a_long_run() {
    for pos in [0, 1, 255, 65_536, 99_999] {
        let mut s = "a".repeat(99_999);
        s.insert(pos, 'z');
        assert_eq!(Solution::first_uniq_char(s), pos as i32);
    }
}
