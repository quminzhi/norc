struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn single_letters() {
    assert_eq!(Solution::convert_to_title(1), "A");
    assert_eq!(Solution::convert_to_title(2), "B");
    assert_eq!(Solution::convert_to_title(25), "Y");
    assert_eq!(Solution::convert_to_title(26), "Z");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn rollovers() {
    assert_eq!(Solution::convert_to_title(27), "AA");
    assert_eq!(Solution::convert_to_title(28), "AB");
    assert_eq!(Solution::convert_to_title(52), "AZ");
    assert_eq!(Solution::convert_to_title(53), "BA");
    assert_eq!(Solution::convert_to_title(701), "ZY");
    assert_eq!(Solution::convert_to_title(702), "ZZ");
    assert_eq!(Solution::convert_to_title(703), "AAA");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn longer_titles() {
    assert_eq!(Solution::convert_to_title(18278), "ZZZ");
    assert_eq!(Solution::convert_to_title(18279), "AAAA");
    assert_eq!(Solution::convert_to_title(i32::MAX), "FXSHRXW");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn every_two_letter_title_in_alphabetical_order() {
    let mut n = 27;
    for first in 'A'..='Z' {
        for second in 'A'..='Z' {
            assert_eq!(
                Solution::convert_to_title(n),
                format!("{first}{second}"),
                "column {n}"
            );
            n += 1;
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0168")]
fn carries_across_multiple_trailing_zs() {
    for (n, expected) in [
        (728, "AAZ"),
        (729, "ABA"),
        (1378, "AZZ"),
        (1379, "BAA"),
        (16384, "XFD"),
        (475_254, "ZZZZ"),
        (475_255, "AAAAA"),
        (12_356_630, "ZZZZZ"),
        (12_356_631, "AAAAAA"),
        (321_272_406, "ZZZZZZ"),
        (321_272_407, "AAAAAAA"),
        (i32::MAX - 1, "FXSHRXV"),
    ] {
        assert_eq!(Solution::convert_to_title(n), expected, "column {n}");
    }
}
