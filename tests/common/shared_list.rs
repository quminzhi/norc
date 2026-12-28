use std::cell::RefCell;
use std::rc::Rc;

pub type Link = Option<Rc<RefCell<ListNode>>>;

pub struct ListNode {
    pub val: i32,
    pub next: Link,
}

pub fn same(a: &Link, b: &Link) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

// Retain the original edges to catch destructive solutions, then break any cycles.
#[derive(Default)]
pub struct Fixture {
    nodes: Vec<(Rc<RefCell<ListNode>>, i32, Link)>,
}

impl Fixture {
    pub fn prepend(&mut self, values: &[i32], mut tail: Link) -> Link {
        for &val in values.iter().rev() {
            let node = Rc::new(RefCell::new(ListNode {
                val,
                next: tail.clone(),
            }));
            self.nodes.push((node.clone(), val, tail));
            tail = Some(node);
        }
        tail
    }

    #[allow(dead_code)]
    pub fn cyclic(&mut self, values: &[i32], pos: Option<usize>) -> (Link, Link) {
        let head = self.prepend(values, None);
        let entry = pos.map(|i| self.nodes[values.len() - 1 - i].0.clone());
        if let Some((last, _, next)) = self.nodes.first_mut() {
            last.borrow_mut().next = entry.clone();
            *next = entry.clone();
        }
        (head, entry)
    }

    pub fn assert_unchanged(&self) {
        for (node, val, next) in &self.nodes {
            let node = node.borrow();
            assert_eq!(node.val, *val);
            assert!(same(&node.next, next), "input links were modified");
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for (node, _, _) in &self.nodes {
            if let Ok(mut node) = node.try_borrow_mut() {
                node.next = None;
            }
        }
    }
}
