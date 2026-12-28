// 207. Course Schedule
// Idea: Repeatedly take a course with no pending prerequisites. A cycle prevents its members
// from entering the ready set.
// Time: O(V + E). Space: O(V + E).

impl Solution {
    pub fn can_finish(num_courses: i32, prerequisites: Vec<Vec<i32>>) -> bool {
        let n = num_courses as usize;
        let mut next = vec![vec![]; n];
        let mut incoming = vec![0; n];
        for edge in prerequisites {
            let (course, prereq) = (edge[0] as usize, edge[1] as usize);
            next[prereq].push(course);
            incoming[course] += 1;
        }
        let mut ready: Vec<usize> = (0..n).filter(|&i| incoming[i] == 0).collect();
        let mut completed = 0;
        while let Some(course) = ready.pop() {
            completed += 1;
            for &other in &next[course] {
                incoming[other] -= 1;
                if incoming[other] == 0 {
                    ready.push(other);
                }
            }
        }
        completed == n
    }
}
