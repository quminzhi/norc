// 171. Excel Sheet Column Number
// Idea: Read the title as a base-26 numeral with digits A through Z valued 1 through 26.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn title_to_number(column_title: String) -> i32 {
        column_title
            .bytes()
            .fold(0, |value, letter| value * 26 + i32::from(letter - b'A' + 1))
    }
}
