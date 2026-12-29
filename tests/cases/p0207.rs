struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn acyclic() {
    assert!(Solution::can_finish(1, vec![]));
    assert!(Solution::can_finish(2, vec![vec![1, 0]]));
    assert!(Solution::can_finish(
        5,
        vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]
    ));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn cycles() {
    assert!(!Solution::can_finish(2, vec![vec![0, 1], vec![1, 0]]));
    assert!(!Solution::can_finish(
        4,
        vec![vec![2, 1], vec![3, 2], vec![1, 3]]
    ));
    assert!(!Solution::can_finish(1, vec![vec![0, 0]]));
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn all_three_course_graphs_checked_against_possible_orders() {
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for mask in 0..512 {
        let edges: Vec<_> = (0..9)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| vec![i / 3, i % 3])
            .collect();
        // rank[c] gives course c's position in a proposed ordering.
        let possible = orders.iter().any(|rank| {
            edges
                .iter()
                .all(|edge| rank[edge[1] as usize] < rank[edge[0] as usize])
        });
        assert_eq!(
            Solution::can_finish(3, edges.clone()),
            possible,
            "{edges:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0207")]
fn adding_one_edge_to_a_long_chain_can_create_a_cycle() {
    let chain: Vec<_> = (1..2000).rev().map(|i| vec![i, i - 1]).collect();
    assert!(Solution::can_finish(2000, chain.clone()));
    for edge in [vec![0, 1999], vec![1500, 1501], vec![1999, 1999]] {
        let mut edges = chain.clone();
        edges.push(edge);
        assert!(!Solution::can_finish(2000, edges));
    }
}
