// 286. Walls and Gates
// Idea: Start breadth-first search at all gates at once. A room is reached at its shortest
// distance, so writing that distance also marks it visited.
// Time: O(rows * cols). Space: O(rows * cols).

#[allow(clippy::ptr_arg)]
impl Solution {
    pub fn walls_and_gates(rooms: &mut Vec<Vec<i32>>) {
        let (m, n) = (rooms.len(), rooms[0].len());
        let mut queue = std::collections::VecDeque::new();
        for (i, row) in rooms.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                if cell == 0 {
                    queue.push_back((i, j));
                }
            }
        }
        while let Some((i, j)) = queue.pop_front() {
            for (r, c) in [
                (i.wrapping_sub(1), j),
                (i + 1, j),
                (i, j.wrapping_sub(1)),
                (i, j + 1),
            ] {
                if r < m && c < n && rooms[r][c] == i32::MAX {
                    rooms[r][c] = rooms[i][j] + 1;
                    queue.push_back((r, c));
                }
            }
        }
    }
}
