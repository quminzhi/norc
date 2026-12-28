// 339. Nested List Weight Sum
// Idea: Descend into sublists with the depth incremented and add each integer's weighted
// contribution.
// Time: O(n) for n items. Space: O(d) for d nesting levels.

impl Solution {
    pub fn depth_sum(nested_list: Vec<NestedInteger>) -> i32 {
        fn sum(items: &[NestedInteger], depth: i32) -> i32 {
            items
                .iter()
                .map(|item| match item {
                    NestedInteger::Int(v) => v * depth,
                    NestedInteger::List(list) => sum(list, depth + 1),
                })
                .sum()
        }
        sum(&nested_list, 1)
    }
}
