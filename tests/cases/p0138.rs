struct Solution;

use std::cell::RefCell;
use std::rc::Rc;
type Link = Option<Rc<RefCell<Node>>>;
struct Node {
    val: i32,
    next: Link,
    random: Link,
}
impl Node {
    fn new(val: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            val,
            next: None,
            random: None,
        }))
    }
}

#[track_caller]
fn check(data: &[(i32, Option<usize>)]) {
    let original: Vec<_> = data.iter().map(|&(v, _)| Node::new(v)).collect();
    for (i, node) in original.iter().enumerate() {
        let mut node = node.borrow_mut();
        node.next = original.get(i + 1).cloned();
        node.random = data[i].1.map(|j| original[j].clone());
    }
    let mut link = Solution::copy_random_list(original.first().cloned());
    let mut copied = Vec::new();
    while let Some(node) = link {
        assert!(
            copied.len() < data.len(),
            "cycle or excess node in next chain"
        );
        assert!(!original.iter().any(|old| Rc::ptr_eq(old, &node)));
        link = node.borrow().next.clone();
        copied.push(node);
    }
    assert_eq!(copied.len(), data.len());
    for nodes in [&original, &copied] {
        for (i, link) in nodes.iter().enumerate() {
            let item = link.borrow();
            assert_eq!(item.val, data[i].0);
            assert_eq!(
                item.next.as_ref().map(Rc::as_ptr),
                nodes.get(i + 1).map(Rc::as_ptr)
            );
            assert_eq!(
                item.random.as_ref().map(Rc::as_ptr),
                data[i].1.map(|j| Rc::as_ptr(&nodes[j]))
            );
        }
    }
    for node in original.iter().chain(&copied) {
        node.borrow_mut().random = None;
        node.borrow_mut().next = None;
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0138")]
fn empty_and_single_node() {
    check(&[]);
    check(&[(2, None)]);
    check(&[(-5, Some(0))]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0138")]
fn forwards_backwards_and_shared_links() {
    check(&[
        (7, None),
        (13, Some(0)),
        (11, Some(4)),
        (10, Some(2)),
        (1, Some(0)),
    ]);
    check(&[(1, Some(1)), (2, Some(0))]);
    check(&[(3, Some(2)), (4, Some(2)), (5, Some(2))]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0138")]
fn repeated_values_do_not_identify_nodes() {
    check(&[(0, Some(1)), (0, Some(2)), (0, Some(0)), (0, None)]);
    check(&[(-7, None), (-7, None)]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0138")]
fn every_random_assignment_on_three_equal_nodes() {
    let targets = [None, Some(0), Some(1), Some(2)];
    for &a in &targets {
        for &b in &targets {
            for &c in &targets {
                check(&[(5, a), (5, b), (5, c)]);
            }
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0138")]
fn random_edges_span_the_entire_chain() {
    for n in [5, 64, 1000] {
        let data: Vec<_> = (0..n).map(|i| ((i % 3) as i32, Some(n - 1 - i))).collect();
        check(&data);
    }
}
