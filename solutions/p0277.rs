// 277. Find the Celebrity
// Idea: Each query eliminates one of two candidates. Verify the survivor against everybody in
// both directions.
// Time: O(n) oracle calls. Space: O(1).

impl Solution {
    pub fn find_celebrity(&self, n: i32) -> i32 {
        let mut candidate = 0;
        for i in 1..n {
            if self.knows(candidate, i) {
                candidate = i;
            }
        }
        for i in 0..n {
            if i != candidate && (self.knows(candidate, i) || !self.knows(i, candidate)) {
                return -1;
            }
        }
        candidate
    }
}
