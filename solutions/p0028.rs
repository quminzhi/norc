// 28. Find the Index of the First Occurrence in a String
// Idea: Use the KMP prefix table to reuse prior matches instead of rewinding the text.
// Time: O(n + m) for text and pattern lengths. Space: O(m).

impl Solution {
    pub fn str_str(haystack: String, needle: String) -> i32 {
        let pattern = needle.as_bytes();
        let mut prefix = vec![0; pattern.len()];
        let mut matched = 0;
        for i in 1..pattern.len() {
            while matched > 0 && pattern[i] != pattern[matched] {
                matched = prefix[matched - 1];
            }
            if pattern[i] == pattern[matched] {
                matched += 1;
            }
            prefix[i] = matched;
        }
        matched = 0;
        for (i, ch) in haystack.bytes().enumerate() {
            while matched > 0 && pattern[matched] != ch {
                matched = prefix[matched - 1];
            }
            if pattern[matched] == ch {
                matched += 1;
            }
            if matched == pattern.len() {
                return (i + 1 - matched) as i32;
            }
        }
        -1
    }
}
