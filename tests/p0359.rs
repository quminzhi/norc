// 359. Logger Rate Limiter (Easy)
// https://leetcode.com/problems/logger-rate-limiter/
// Local Rust adaptation. Premium problem, original Rust signature not verified.
//
// For messages arriving in nondecreasing timestamp order (seconds), decide whether to print
// each message. A message may print again only after at least ten seconds have elapsed since
// it last printed. Suppressed attempts do not extend the wait. Different messages have
// independent limits.

#[cfg(not(feature = "reference"))]
struct Logger {}
#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Logger {
    fn new() -> Self {
        todo!()
    }
    fn should_print_message(&mut self, timestamp: i32, message: String) -> bool {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0359.rs");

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
