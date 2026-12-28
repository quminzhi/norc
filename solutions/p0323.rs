// 323. Number of Connected Components in an Undirected Graph
// Idea: Start a traversal at each unseen vertex and mark its entire component.
// Time: O(n + e) for e edges. Space: O(n + e).

impl Solution {
    pub fn count_components(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        let mut adj = vec![Vec::new(); n as usize];
        for edge in edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            adj[a].push(b);
            adj[b].push(a);
        }
        let mut seen = vec![false; adj.len()];
        let mut count = 0;
        for start in 0..adj.len() {
            if seen[start] {
                continue;
            }
            count += 1;
            seen[start] = true;
            let mut stack = vec![start];
            while let Some(u) = stack.pop() {
                for &v in &adj[u] {
                    if !seen[v] {
                        seen[v] = true;
                        stack.push(v);
                    }
                }
            }
        }
        count
    }
}
