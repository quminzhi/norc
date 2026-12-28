// 263. Ugly Number
// Idea: Reject nonpositive inputs. Divide out all powers of 2, 3 and 5, then check whether
// the remainder is 1.
// Time: O(log n) for positive n. Space: O(1).

impl Solution {
    pub fn is_ugly(n: i32) -> bool {
        if n <= 0 {
            return false;
        }
        let mut value = n;
        for p in [2, 3, 5] {
            while value % p == 0 {
                value /= p;
            }
        }
        value == 1
    }
}
