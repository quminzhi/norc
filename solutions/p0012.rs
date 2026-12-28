// 12. Integer to Roman
// Idea: Consume Roman tokens in descending value, including the six subtractive pairs.
// Time: O(1) for 1 to 3999. Space: O(1).

impl Solution {
    pub fn int_to_roman(mut num: i32) -> String {
        let tokens = [
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];
        let mut roman = String::new();
        for (value, token) in tokens {
            while num >= value {
                roman.push_str(token);
                num -= value;
            }
        }
        roman
    }
}
