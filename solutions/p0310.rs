// 310. Minimum Height Trees
// Idea: Peel the outermost layer of leaves simultaneously. The midpoint or middle pair of a
// longest path survives until at most two vertices remain.
// Time: O(n). Space: O(n).

impl Solution {
    pub fn find_min_height_trees(n: i32, edges: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        if n == 1 {
            return vec![0];
        }
        let mut adj = vec![vec![]; n];
        let mut degree = vec![0; n];
        for edge in edges {
            let (a, b) = (edge[0] as usize, edge[1] as usize);
            adj[a].push(b);
            adj[b].push(a);
            degree[a] += 1;
            degree[b] += 1;
        }
        let mut leaves: Vec<_> = (0..n).filter(|&v| degree[v] == 1).collect();
        let mut remaining = n;
        while remaining > 2 {
            remaining -= leaves.len();
            let mut next = vec![];
            for leaf in leaves {
                degree[leaf] = 0;
                for &v in &adj[leaf] {
                    if degree[v] > 0 {
                        degree[v] -= 1;
                        if degree[v] == 1 {
                            next.push(v);
                        }
                    }
                }
            }
            leaves = next;
        }
        leaves.into_iter().map(|v| v as i32).collect()
    }
}
