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
