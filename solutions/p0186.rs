// 186. Reverse Words in a String II
// Idea: Reverse all characters, then reverse each word to restore its spelling.
// Time: O(n). Space: O(1).

impl Solution {
    #[allow(clippy::ptr_arg)]
    pub fn reverse_words(s: &mut Vec<char>) {
        s.reverse();
        for word in s.split_mut(|&ch| ch == ' ') {
            word.reverse();
        }
    }
}
