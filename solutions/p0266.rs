// 266. Palindrome Permutation
// Idea: Toggle a bit for each letter. A palindrome permits at most one letter with odd
// multiplicity.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn can_permute_palindrome(s: String) -> bool {
        let mut odd = 0u32;
        for b in s.bytes() {
            odd ^= 1 << (b - b'a');
        }
        odd.count_ones() <= 1
    }
}
