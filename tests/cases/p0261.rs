struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn connected_and_disconnected() {
    assert!(Solution::valid_tree(
        5,
        vec![vec![0, 1], vec![0, 2], vec![0, 3], vec![1, 4]]
    ));
    assert!(!Solution::valid_tree(3, vec![vec![0, 1]]));
    assert!(Solution::valid_tree(
        4,
        vec![vec![2, 3], vec![0, 1], vec![2, 1]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn cycles_and_isolated_vertices() {
    assert!(Solution::valid_tree(1, vec![]));
    assert!(!Solution::valid_tree(2, vec![]));
    assert!(!Solution::valid_tree(
        3,
        vec![vec![0, 1], vec![1, 2], vec![2, 0]]
    ));
    assert!(!Solution::valid_tree(
        4,
        vec![vec![0, 1], vec![1, 2], vec![2, 0]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn every_five_vertex_graph_matches_the_cut_criterion() {
    let pairs: Vec<_> = (0..5)
        .flat_map(|u| (u + 1..5).map(move |v| [u, v]))
        .collect();
    for mask in 0..1 << pairs.len() {
        let edges: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, e)| e.to_vec())
            .collect();
        // Connected iff every nontrivial partition has a crossing edge.
        let connected = (1..31).all(|side| {
            edges
                .iter()
                .any(|e| (side >> e[0]) & 1 != (side >> e[1]) & 1)
        });
        let want = edges.len() == 4 && connected;
        assert_eq!(Solution::valid_tree(5, edges.clone()), want, "{edges:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0261")]
fn edge_order_and_orientation_are_irrelevant() {
    for n in [2, 5, 20, 127] {
        let edges: Vec<_> = (1..n).rev().map(|i| vec![i, (i - 1) / 2]).collect();
        assert!(Solution::valid_tree(n, edges));
    }
    assert!(!Solution::valid_tree(
        5,
        vec![vec![0, 1], vec![3, 4], vec![4, 2], vec![2, 3]]
    ));
}
