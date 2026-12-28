// 38. Count and Say
// Idea: Build each new term by counting consecutive equal digits in the preceding term.
// Time: O(sum of generated term lengths). Space: O(longest term length).

impl Solution {
    pub fn count_and_say(n: i32) -> String {
        let mut term = String::from("1");
        for _ in 1..n {
            let digits = term.as_bytes();
            let mut next = String::new();
            let mut start = 0;
            while start < digits.len() {
                let mut end = start + 1;
                while end < digits.len() && digits[end] == digits[start] {
                    end += 1;
                }
                next.push_str(&(end - start).to_string());
                next.push(digits[start] as char);
                start = end;
            }
            term = next;
        }
        term
    }
}
