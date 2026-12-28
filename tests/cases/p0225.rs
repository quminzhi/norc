#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn last_in_first_out() {
    let mut s = MyStack::new();
    assert!(s.empty());
    s.push(1);
    s.push(2);
    assert_eq!(s.top(), 2);
    assert_eq!(s.top(), 2);
    assert_eq!(s.pop(), 2);
    assert!(!s.empty());
    assert_eq!(s.pop(), 1);
    assert!(s.empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn interleaved_and_repeated_values() {
    let mut s = MyStack::new();
    s.push(3);
    s.push(3);
    s.push(5);
    assert_eq!(s.pop(), 5);
    s.push(8);
    assert_eq!(s.pop(), 8);
    assert_eq!(s.pop(), 3);
    assert_eq!(s.pop(), 3);
    s.push(7);
    assert_eq!(s.top(), 7);
}
