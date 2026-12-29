#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    pub fn new(val: i32) -> Self {
        Self { val, next: None }
    }
}

pub fn list(values: &[i32]) -> Option<Box<ListNode>> {
    values.iter().rev().fold(None, |next, &val| {
        let mut node = Box::new(ListNode::new(val));
        node.next = next;
        Some(node)
    })
}

// Compare identities without dereferencing any pointers after the list is moved.
#[allow(dead_code)]
pub fn addresses(head: &Option<Box<ListNode>>) -> Vec<*const ListNode> {
    let mut node = head.as_deref();
    let mut result = Vec::new();
    while let Some(current) = node {
        result.push(std::ptr::from_ref(current));
        node = current.next.as_deref();
    }
    result
}

// Consuming the links avoids recursive equality, debug formatting and drop.
#[allow(dead_code)]
pub fn assert_list(mut head: Option<Box<ListNode>>, expected: &[i32]) {
    let mut actual = Vec::with_capacity(expected.len());
    while let Some(node) = head {
        actual.push(node.val);
        head = node.next;
    }
    assert_eq!(actual, expected);
}
