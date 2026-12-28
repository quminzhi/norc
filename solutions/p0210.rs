// 210. Course Schedule II
// Idea: Append each ready course and decrement the prerequisite counts of its dependents. A
// short ordering indicates a cycle.
// Time: O(V + E). Space: O(V + E).

impl Solution {
    pub fn find_order(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> Vec<i32> {
        let n = num_courses as usize;
        let mut next = vec![vec![]; n];
        let mut incoming = vec![0; n];
        for edge in prerequisites {
            let (course, prereq) = (edge[0] as usize, edge[1] as usize);
            next[prereq].push(course);
            incoming[course] += 1;
        }
        let mut ready: Vec<usize> = (0..n).filter(|&i| incoming[i] == 0).collect();
        let mut order = Vec::new();
        while let Some(course) = ready.pop() {
            order.push(course as i32);
            for &other in &next[course] {
                incoming[other] -= 1;
                if incoming[other] == 0 {
                    ready.push(other);
                }
            }
        }
        if order.len() == n {
            order
        } else {
            vec![]
        }
    }
}
