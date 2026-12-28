// 370. Range Addition
// Idea: Record each update as two opposite boundary changes, then take prefix sums to
// reconstruct the values.
// Time: O(length + number of updates). Space: O(1) beyond output.

impl Solution {
    pub fn get_modified_array(length: i32, updates: Vec<Vec<i32>>) -> Vec<i32> {
        let mut result = vec![0; length as usize];
        for u in updates {
            result[u[0] as usize] += u[2];
            if let Some(after) = result.get_mut(u[1] as usize + 1) {
                *after -= u[2];
            }
        }
        let mut value = 0;
        for x in &mut result {
            value += *x;
            *x = value;
        }
        result
    }
}
