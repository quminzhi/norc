// 246. Strobogrammatic Number
// Idea: Pair the original digits with their reverse and accept only valid rotation pairs.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn is_strobogrammatic(num: String) -> bool {
        num.bytes().zip(num.bytes().rev()).all(|pair| {
            matches!(
                pair,
                (b'0', b'0') | (b'1', b'1') | (b'8', b'8') | (b'6', b'9') | (b'9', b'6')
            )
        })
    }
}
