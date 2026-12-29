struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn examples() {
    assert_eq!(
        Solution::min_distance("horse".to_owned(), "ros".to_owned()),
        3
    );
    assert_eq!(
        Solution::min_distance("intention".to_owned(), "execution".to_owned()),
        5
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn empty_or_equal() {
    assert_eq!(Solution::min_distance("".to_owned(), "".to_owned()), 0);
    assert_eq!(Solution::min_distance("".to_owned(), "rust".to_owned()), 4);
    assert_eq!(Solution::min_distance("abc".to_owned(), "".to_owned()), 3);
    assert_eq!(
        Solution::min_distance("same".to_owned(), "same".to_owned()),
        0
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn different_edit_types() {
    assert_eq!(
        Solution::min_distance("cat".to_owned(), "cut".to_owned()),
        1
    );
    assert_eq!(
        Solution::min_distance("cat".to_owned(), "coat".to_owned()),
        1
    );
    assert_eq!(
        Solution::min_distance("coat".to_owned(), "cat".to_owned()),
        1
    );
    assert_eq!(Solution::min_distance("ab".to_owned(), "ba".to_owned()), 2);
    assert_eq!(
        Solution::min_distance("kitten".to_owned(), "sitting".to_owned()),
        3
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn shifts_are_cheaper_than_replacing_every_position() {
    for (a, b, edits) in [
        ("abcdef", "bcdefa", 2),
        ("abcabc", "cabcab", 2),
        ("aaaa", "baaaab", 2),
        ("flaw", "lawn", 2),
        ("sunday", "saturday", 3),
        ("book", "back", 2),
    ] {
        assert_eq!(Solution::min_distance(a.into(), b.into()), edits);
        assert_eq!(Solution::min_distance(b.into(), a.into()), edits);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0072")]
fn one_short_word_and_long_homogeneous_inputs() {
    for (left, right) in [(1, 500), (500, 7), (250, 250), (499, 500)] {
        assert_eq!(
            Solution::min_distance("a".repeat(left), "b".repeat(right)),
            left.max(right) as i32
        );
        assert_eq!(
            Solution::min_distance("a".repeat(left), "a".repeat(right)),
            left.abs_diff(right) as i32
        );
    }
}
