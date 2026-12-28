// 261. Graph Valid Tree
// Idea: A tree has n-1 edges. With that count fixed, a traversal from vertex zero only needs
// to check connectivity.
// Time: O(n + e) for e edges. Space: O(n + e).

impl Solution {
    pub fn valid_tree(n: i32, edges: Vec<Vec<i32>>) -> bool {
        let n = n as usize;
        if edges.len() != n - 1 {
            return false;
        }
        let mut adj = vec![Vec::new(); n];
        for edge in edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            adj[a].push(b);
            adj[b].push(a);
        }
        let mut seen = vec![false; n];
        let mut stack = vec![0];
        seen[0] = true;
        while let Some(v) = stack.pop() {
            for &w in &adj[v] {
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w);
                }
            }
        }
        seen.into_iter().all(|seen| seen)
    }
}
