struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn inserted_letter() {
    assert_eq!(
        Solution::find_the_difference("abcd".to_owned(), "abcde".to_owned()),
        'e'
    );
    assert_eq!(
        Solution::find_the_difference("".to_owned(), "y".to_owned()),
        'y'
    );
    assert_eq!(
        Solution::find_the_difference("abc".to_owned(), "zcba".to_owned()),
        'z'
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn repeated_letters() {
    assert_eq!(
        Solution::find_the_difference("a".to_owned(), "aa".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("abac".to_owned(), "baaca".to_owned()),
        'a'
    );
    assert_eq!(
        Solution::find_the_difference("aaaa".to_owned(), "aabaa".to_owned()),
        'b'
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn every_extra_letter_in_an_already_full_alphabet() {
    let source = "abcdefghijklmnopqrstuvwxyz";
    for c in 'a'..='z' {
        let mut t: String = source.chars().rev().collect();
        t.insert(13, c);
        assert_eq!(Solution::find_the_difference(source.into(), t), c);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0389")]
fn high_multiplicity_and_extra_letters_at_each_end() {
    for n in [2, 15, 255, 256, 999, 1000] {
        let s = "y".repeat(n);
        for c in ['a', 'y', 'z'] {
            assert_eq!(
                Solution::find_the_difference(s.clone(), format!("{c}{s}")),
                c
            );
            assert_eq!(
                Solution::find_the_difference(s.clone(), format!("{s}{c}")),
                c
            );
        }
    }
}
