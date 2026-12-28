use super::Solution;
use std::cell::RefCell;
use std::rc::Rc;

pub type Link = Option<Rc<RefCell<Node>>>;

pub struct Node {
    pub val: i32,
    pub left: Link,
    pub right: Link,
    pub next: Link,
}

fn node(val: i32) -> Rc<RefCell<Node>> {
    Rc::new(RefCell::new(Node {
        val,
        left: None,
        right: None,
        next: None,
    }))
}

fn address(link: &Link) -> Option<*const RefCell<Node>> {
    link.as_ref().map(Rc::as_ptr)
}

// Keep handles to every original node, including ones a broken solution might detach.
pub fn check(input: &[Option<i32>]) {
    let mut values = input.iter().copied();
    let root = values.next().flatten().map(node);
    let mut level: Vec<_> = root.iter().cloned().collect();
    let mut expected = Vec::new();
    while !level.is_empty() {
        let mut children = Vec::new();
        for (i, current) in level.iter().enumerate() {
            let mut item = current.borrow_mut();
            item.left = values.next().flatten().map(node);
            item.right = values.next().flatten().map(node);
            children.extend(item.left.iter().chain(&item.right).cloned());
            expected.push((
                current.clone(),
                item.val,
                address(&item.left),
                address(&item.right),
                level.get(i + 1).map(Rc::as_ptr),
            ));
        }
        level = children;
    }
    assert!(values.all(|v| v.is_none()));
    let result = Solution::connect(root.clone());
    assert_eq!(address(&result), address(&root), "return the original root");
    for (node, val, left, right, next) in expected {
        let node = node.borrow();
        assert_eq!(
            (node.val, address(&node.left), address(&node.right)),
            (val, left, right)
        );
        assert_eq!(
            address(&node.next),
            next,
            "wrong next link at {val} in {input:?}"
        );
    }
}
