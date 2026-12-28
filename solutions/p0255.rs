// 255. Verify Preorder Sequence in Binary Search Tree
// Idea: Store pending ancestors in the consumed prefix. Popping an ancestor enters its right
// subtree and raises the minimum allowed key.
// Time: O(n). Space: O(1) auxiliary.

impl Solution {
    pub fn verify_preorder(preorder: Vec<i32>) -> bool {
        let mut preorder = preorder;
        let mut top = 0;
        let mut lower = None;
        for i in 0..preorder.len() {
            let key = preorder[i];
            if lower.is_some_and(|bound| key <= bound) {
                return false;
            }
            while top > 0 && preorder[top - 1] < key {
                top -= 1;
                lower = Some(preorder[top]);
            }
            preorder[top] = key;
            top += 1;
        }
        true
    }
}
