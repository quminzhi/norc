#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0155")]
fn top_and_minimum_can_differ() {
    let mut stack = MinStack::new();
    stack.push(-2);
    stack.push(0);
    stack.push(-3);
    assert_eq!(stack.get_min(), -3);
    stack.pop();
    assert_eq!(stack.top(), 0);
    assert_eq!(stack.get_min(), -2);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0155")]
fn duplicate_minima_survive_one_pop() {
    let mut stack = MinStack::new();
    for x in [5, 1, 4, 1] {
        stack.push(x);
    }
    stack.pop();
    assert_eq!(stack.get_min(), 1);
    assert_eq!(stack.top(), 4);
    stack.pop();
    stack.pop();
    assert_eq!(stack.get_min(), 5);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0155")]
fn extremes_do_not_overflow() {
    let mut stack = MinStack::new();
    stack.push(i32::MAX);
    stack.push(i32::MIN);
    stack.push(i32::MAX);
    assert_eq!(stack.top(), i32::MAX);
    assert_eq!(stack.get_min(), i32::MIN);
    stack.pop();
    stack.pop();
    assert_eq!(stack.get_min(), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0155")]
fn refill_after_emptying() {
    let mut stack = MinStack::new();
    stack.push(-9);
    stack.pop();
    stack.push(8);
    assert_eq!(stack.top(), 8);
    assert_eq!(stack.get_min(), 8);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0155")]
fn repeated_queries_have_no_side_effects() {
    let mut stack = MinStack::new();
    stack.push(0);
    stack.push(4);
    for _ in 0..3 {
        assert_eq!(stack.get_min(), 0);
        assert_eq!(stack.top(), 4);
    }
}
