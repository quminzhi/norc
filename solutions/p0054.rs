// 54. Spiral Matrix
// Idea: Peel one perimeter at a time, checking that a bottom row and left column still remain.
// Time: O(m * n). Space: O(1) auxiliary.

impl Solution {
    pub fn spiral_order(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let (mut top, mut bottom) = (0, matrix.len());
        let (mut left, mut right) = (0, matrix[0].len());
        let mut order = Vec::with_capacity(bottom * right);
        while top < bottom && left < right {
            order.extend_from_slice(&matrix[top][left..right]);
            top += 1;
            right -= 1;
            for row in &matrix[top..bottom] {
                order.push(row[right]);
            }
            if top == bottom || left == right {
                break;
            }
            bottom -= 1;
            order.extend(matrix[bottom][left..right].iter().rev().copied());
            for row in matrix[top..bottom].iter().rev() {
                order.push(row[left]);
            }
            left += 1;
        }
        order
    }
}
