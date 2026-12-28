// 116. Populating Next Right Pointers in Each Node
// Idea: Follow the previous level across a perfect tree to connect siblings and neighboring cousins.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn connect(root: Link) -> Link {
        let mut first = root.clone();
        while let Some(node) = first {
            let Some(leftmost) = node.borrow().left.clone() else {
                break;
            };
            let mut current = Some(node);
            while let Some(parent) = current {
                let parent = parent.borrow();
                let left = parent.left.as_ref().unwrap();
                let right = parent.right.as_ref().unwrap();
                left.borrow_mut().next = Some(right.clone());
                right.borrow_mut().next = parent
                    .next
                    .as_ref()
                    .and_then(|next| next.borrow().left.clone());
                current = parent.next.clone();
            }
            first = Some(leftmost);
        }
        root
    }
}
