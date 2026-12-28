// 138. Copy List with Random Pointer (Medium)
// https://leetcode.com/problems/copy-list-with-random-pointer/
// Local Rust adaptation. The online judge does not list a Rust template.
//
// Deep-copy a list of at most 1000 nodes. Alongside next, each node has a random link
// pointing to any node in the list (possibly itself) or None. Preserve all values and both
// kinds of links, including shared destinations. Allocate a distinct copy for every node and
// leave the input unchanged. The next chain terminates. A Link is Option<Rc<RefCell<Node>>>.

#[cfg(not(feature = "reference"))]
#[allow(unused_variables)]
impl Solution {
    pub fn copy_random_list(head: Link) -> Link {
        todo!()
    }
}

// Local tests only
#[cfg(feature = "reference")]
include!("../solutions/p0138.rs");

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
