// Like a chain of std::unique_ptr, a chain of Box values can drop recursively.
// Take the next link out of each node before releasing it.

type Link = Option<Box<Node>>;

struct Node {
    value: i32,
    next: Link,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!(
            "Dropping node {}, has next = {}",
            self.value,
            self.next.is_some()
        );
    }
}

fn pop(head: &mut Link) -> Option<i32> {
    let mut node = head.take()?;
    *head = node.next.take();
    Some(node.value)
}

fn main() {
    let mut head = None;
    for value in 1..=3 {
        head = Some(Box::new(Node { value, next: head }));
    }
    while let Some(value) = pop(&mut head) {
        println!("Popped {value}");
    }
    // Try replacing the loop with drop(head). Which nodes still own their tail?
}

#[test]
fn last_pop_empties_the_list() {
    let mut head = Some(Box::new(Node {
        value: 7,
        next: None,
    }));
    assert_eq!(pop(&mut head), Some(7));
    assert_eq!(pop(&mut head), None);
}
