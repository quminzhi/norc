// 134. Gas Station
// Idea: A deficit rules out every start since the last reset. A full lap requires nonnegative total gas.
// Time: O(n). Space: O(1).

impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {
        let (mut total, mut tank, mut start) = (0, 0, 0);
        for (i, (fuel, price)) in gas.into_iter().zip(cost).enumerate() {
            total += fuel - price;
            tank += fuel - price;
            if tank < 0 {
                start = i + 1;
                tank = 0;
            }
        }
        if total >= 0 {
            start as i32
        } else {
            -1
        }
    }
}
