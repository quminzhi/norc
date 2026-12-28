// 179. Largest Number
// Idea: Order each pair by the larger concatenation, comparing chained byte iterators without allocating.
// Time: O(d*n log n) for at most d digits per integer. Space: O(d*n).

impl Solution {
    pub fn largest_number(nums: Vec<i32>) -> String {
        let mut parts: Vec<String> = nums.iter().map(i32::to_string).collect();
        parts.sort_unstable_by(|a, b| b.bytes().chain(a.bytes()).cmp(a.bytes().chain(b.bytes())));
        if parts[0] == "0" {
            "0".into()
        } else {
            parts.concat()
        }
    }
}
