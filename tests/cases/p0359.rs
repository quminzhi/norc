#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0359")]
fn wait_for_ten_seconds() {
    let mut l = Logger::new();
    assert!(l.should_print_message(1, "foo".into()));
    assert!(!l.should_print_message(1, "foo".into()));
    assert!(!l.should_print_message(10, "foo".into()));
    assert!(l.should_print_message(11, "foo".into()));
    assert!(l.should_print_message(21, "foo".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0359")]
fn independent_messages() {
    let mut l = Logger::new();
    for text in ["a", "b", "A"] {
        assert!(l.should_print_message(0, text.into()));
    }
    assert!(!l.should_print_message(5, "b".into()));
    assert!(l.should_print_message(10, "b".into()));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0359")]
fn suppressed_calls_do_not_postpone_eligibility() {
    let mut logger = Logger::new();
    for t in 100..=140 {
        assert_eq!(
            logger.should_print_message(t, "repeat".into()),
            t % 10 == 0,
            "at {t}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0359")]
fn interleaved_messages_keep_separate_clocks() {
    let mut logger = Logger::new();
    for (t, text, ok) in [
        (3, "ab", true),
        (3, "abc", true),
        (4, "abc", false),
        (6, "a", true),
        (12, "ab", false),
        (13, "abc", true),
        (15, "a", false),
        (16, "a", true),
        (17, "ab", true),
        (22, "abc", false),
        (23, "abc", true),
        (100_000, "a", true),
    ] {
        assert_eq!(
            logger.should_print_message(t, text.into()),
            ok,
            "{t} {text}"
        );
    }
}
