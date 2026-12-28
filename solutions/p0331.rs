// 331. Verify Preorder Serialization of a Binary Tree
// Idea: Every token consumes an open child slot. A real node creates two more. Require
// exactly zero slots at the end.
// Time: O(n) for n characters. Space: O(1).

impl Solution {
    pub fn is_valid_serialization(preorder: String) -> bool {
        let mut slots = 1;
        for token in preorder.split(',') {
            if slots == 0 {
                return false;
            }
            slots -= 1;
            if token != "#" {
                slots += 2;
            }
        }
        slots == 0
    }
}
