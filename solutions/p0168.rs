// 168. Excel Sheet Column Title
// Idea: Subtract one before each base-26 step so A maps to the first digit and Z to the last.
// Time: O(log n). Space: O(1) beyond output.

impl Solution {
    pub fn convert_to_title(column_number: i32) -> String {
        let mut n = column_number;
        let mut title = Vec::new();
        while n > 0 {
            n -= 1;
            title.push(b'A' + (n % 26) as u8);
            n /= 26;
        }
        title.reverse();
        String::from_utf8(title).unwrap()
    }
}
