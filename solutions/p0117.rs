// 117. Populating Next Right Pointers in Each Node II
// Idea: Traverse current next links while appending each existing child to the next level.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn connect(root: Link) -> Link {
        let mut current = root.clone();
        while current.is_some() {
            let (mut first, mut last): (Link, Link) = (None, None);
            while let Some(parent) = current {
                let parent = parent.borrow();
                for child in parent.left.iter().chain(&parent.right) {
                    if let Some(tail) = last {
                        tail.borrow_mut().next = Some(child.clone());
                    } else {
                        first = Some(child.clone());
                    }
                    last = Some(child.clone());
                }
                current = parent.next.clone();
            }
            current = first;
        }
        root
    }
}
