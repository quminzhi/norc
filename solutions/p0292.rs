// 292. Nim Game
// Idea: Multiples of four are losing positions. Any move from one lets the opponent complete
// a block of four, while every other position can move to a multiple of four.
// Time: O(1). Space: O(1).

impl Solution {
    pub fn can_win_nim(n: i32) -> bool {
        n % 4 != 0
    }
}
