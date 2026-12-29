#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn first_in_first_out() {
    let mut q = MyQueue::new();
    assert!(q.empty());
    q.push(1);
    q.push(2);
    assert_eq!(q.peek(), 1);
    assert_eq!(q.peek(), 1);
    assert_eq!(q.pop(), 1);
    assert!(!q.empty());
    assert_eq!(q.pop(), 2);
    assert!(q.empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn interleaved_batches() {
    let mut q = MyQueue::new();
    q.push(3);
    q.push(3);
    q.push(5);
    assert_eq!(q.pop(), 3);
    q.push(9);
    q.push(8);
    assert_eq!(q.pop(), 3);
    assert_eq!(q.peek(), 5);
    assert_eq!(q.pop(), 5);
    assert_eq!(q.pop(), 9);
    assert_eq!(q.pop(), 8);
    q.push(1);
    assert_eq!(q.peek(), 1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn both_stacks_hold_elements_through_repeated_peeks() {
    let mut queue = MyQueue::new();
    for n in [1, 2, 3] {
        queue.push(n);
    }
    for n in 1..=6 {
        assert_eq!(queue.peek(), n);
        queue.push(n + 3);
        assert_eq!(queue.peek(), n);
        assert_eq!(queue.pop(), n);
    }
    for n in 7..=9 {
        assert_eq!(queue.pop(), n);
    }
    assert!(queue.empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0232")]
fn exhaust_short_operation_sequences_against_fifo_model() {
    for ops in 0..64 {
        let mut queue = MyQueue::new();
        let mut model = std::collections::VecDeque::new();
        for i in 0..6 {
            if model.is_empty() || ops & (1 << i) == 0 {
                queue.push(i + 1);
                model.push_back(i + 1);
            } else {
                assert_eq!(queue.pop(), model.pop_front().unwrap());
            }
            assert_eq!(queue.empty(), model.is_empty());
            if let Some(&front) = model.front() {
                assert_eq!(queue.peek(), front);
            }
        }
        while let Some(front) = model.pop_front() {
            assert_eq!(queue.pop(), front);
        }
        assert!(queue.empty());
    }
}
