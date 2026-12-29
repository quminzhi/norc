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

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn repeated_reuse_after_draining() {
    let mut stack = MyStack::new();
    for x in [9, 1, 9, 2, 3, 9] {
        stack.push(x);
        assert!(!stack.empty());
        assert_eq!(stack.top(), x);
        assert_eq!(stack.pop(), x);
        assert!(stack.empty());
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0225")]
fn mixed_traces_agree_with_vector_stack() {
    for ops in 0..64 {
        let mut stack = MyStack::new();
        let mut model = Vec::new();
        for i in 0..6 {
            if model.is_empty() || ops & (1 << i) == 0 {
                stack.push(i + 1);
                model.push(i + 1);
            } else {
                assert_eq!(stack.pop(), model.pop().unwrap());
            }
            assert_eq!(stack.empty(), model.is_empty());
            if let Some(&top) = model.last() {
                assert_eq!(stack.top(), top);
            }
        }
        while let Some(top) = model.pop() {
            assert_eq!(stack.pop(), top);
        }
        assert!(stack.empty());
    }
}
