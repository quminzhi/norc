struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn frequency_matters() {
    assert!(!Solution::can_construct("a".to_owned(), "b".to_owned()));
    assert!(!Solution::can_construct("aa".to_owned(), "ab".to_owned()));
    assert!(Solution::can_construct("aa".to_owned(), "aab".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn order_and_surplus() {
    assert!(Solution::can_construct("az".to_owned(), "za".to_owned()));
    assert!(Solution::can_construct(
        "book".to_owned(),
        "koobextra".to_owned()
    ));
    assert!(!Solution::can_construct("abc".to_owned(), "ab".to_owned()));
    assert!(!Solution::can_construct("abc".to_owned(), "aac".to_owned()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn counts_beyond_a_byte_and_a_missing_final_letter() {
    let note = "z".repeat(65_536);
    assert!(Solution::can_construct(note.clone(), note.clone()));
    assert!(!Solution::can_construct(note.clone(), "z".repeat(65_535)));
    assert!(!Solution::can_construct(
        format!("{note}a"),
        format!("b{note}")
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0383")]
fn each_letter_can_be_the_only_shortage() {
    let alphabet = "abcdefghijklmnopqrstuvwxyz";
    for (i, c) in alphabet.char_indices() {
        let mut magazine = alphabet.to_owned();
        magazine.remove(i);
        magazine.push(if c == 'a' { 'z' } else { 'a' });
        assert!(
            !Solution::can_construct(alphabet.into(), magazine),
            "missing {c}"
        );
        assert!(Solution::can_construct(
            format!("{alphabet}{c}"),
            format!("{c}{alphabet}")
        ));
    }
}
