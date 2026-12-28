use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;

pub type Tree = Option<Rc<RefCell<TreeNode>>>;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Tree,
    pub right: Tree,
}

impl TreeNode {
    pub fn new(val: i32) -> Self {
        Self {
            val,
            left: None,
            right: None,
        }
    }
}

// Keep test inputs close to LeetCode's compact level-order notation.
#[allow(non_upper_case_globals, dead_code)]
pub const null: Option<i32> = None;

#[allow(unused_macros)]
macro_rules! tree {
    ($($value:expr),* $(,)?) => {
        tree_support::tree(&[$(Option::<i32>::from($value)),*])
    };
}

#[allow(dead_code)]
pub fn tree(values: &[Option<i32>]) -> Tree {
    let node = |v| Rc::new(RefCell::new(TreeNode::new(v)));
    let mut input = values.iter().copied();
    let root = node(input.next()??);
    let mut queue = VecDeque::from([root.clone()]);
    while let Some(parent) = queue.pop_front() {
        let mut parent = parent.borrow_mut();
        parent.left = input.next().flatten().map(node);
        parent.right = input.next().flatten().map(node);
        queue.extend(parent.left.iter().chain(&parent.right).cloned());
    }
    assert!(input.all(|v| v.is_none()), "unreachable nodes in test data");
    Some(root)
}

#[allow(dead_code)]
pub fn levels(root: &Tree) -> Vec<Option<i32>> {
    let mut queue = VecDeque::from([root.clone()]);
    let mut seen = HashSet::new();
    let mut values = Vec::new();
    while let Some(link) = queue.pop_front() {
        values.push(link.map(|node| {
            assert!(seen.insert(Rc::as_ptr(&node)), "cycle or repeated node");
            let node = node.borrow();
            queue.push_back(node.left.clone());
            queue.push_back(node.right.clone());
            node.val
        }));
    }
    while values.last() == Some(&None) {
        values.pop();
    }
    values
}
