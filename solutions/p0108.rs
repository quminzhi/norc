// 108. Convert Sorted Array to Binary Search Tree
// Idea: Choose each slice midpoint as its root so subtree sizes differ by at most one.
// Time: O(n). Space: O(log n) stack, excluding output.

use std::cell::RefCell;
use std::rc::Rc;

impl Solution {
    pub fn sorted_array_to_bst(nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        fn build(nums: &[i32]) -> Option<Rc<RefCell<TreeNode>>> {
            if nums.is_empty() {
                return None;
            }
            let mid = nums.len() / 2;
            let mut root = TreeNode::new(nums[mid]);
            root.left = build(&nums[..mid]);
            root.right = build(&nums[mid + 1..]);
            Some(Rc::new(RefCell::new(root)))
        }
        build(&nums)
    }
}
