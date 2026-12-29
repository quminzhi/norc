struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn examples() {
    assert_eq!(Solution::length_of_last_word("Hello World".to_owned()), 5);
    assert_eq!(
        Solution::length_of_last_word("   fly me   to   the moon  ".to_owned()),
        4
    );
    assert_eq!(
        Solution::length_of_last_word("luffy is still joyboy".to_owned()),
        6
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn one_word() {
    assert_eq!(Solution::length_of_last_word("a".to_owned()), 1);
    assert_eq!(
        Solution::length_of_last_word("   MixedCase   ".to_owned()),
        9
    );
    assert_eq!(Solution::length_of_last_word("rust".to_owned()), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn uneven_spacing() {
    assert_eq!(
        Solution::length_of_last_word("alpha     Z   ".to_owned()),
        1
    );
    assert_eq!(
        Solution::length_of_last_word(" test  a   longerWord".to_owned()),
        10
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn varying_space_counts_leave_the_final_word_unchanged() {
    for leading in [0, 1, 7] {
        for trailing in [0, 1, 99] {
            let text = format!(
                "{}first    A  eNd{}",
                " ".repeat(leading),
                " ".repeat(trailing)
            );
            assert_eq!(Solution::length_of_last_word(text), 3);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0058")]
fn word_or_padding_uses_the_entire_input_budget() {
    assert_eq!(Solution::length_of_last_word("aZ".repeat(5000)), 10_000);
    assert_eq!(Solution::length_of_last_word(" ".repeat(9_999) + "a"), 1);
    assert_eq!(
        Solution::length_of_last_word("Z".to_owned() + &" ".repeat(9_999)),
        1
    );
    assert_eq!(Solution::length_of_last_word("a ".repeat(5000)), 1);
}
