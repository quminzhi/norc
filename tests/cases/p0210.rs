struct Solution;

#[track_caller]
fn check(n: i32, edges: Vec<Vec<i32>>) {
    let order = Solution::find_order(n, edges.clone());
    assert_eq!(order.len(), n as usize);
    let mut positions = vec![None; n as usize];
    for (i, c) in order.into_iter().enumerate() {
        assert!((0..n).contains(&c));
        assert_eq!(positions[c as usize].replace(i), None, "duplicate course");
    }
    for e in edges {
        assert!(
            positions[e[1] as usize] < positions[e[0] as usize],
            "violated prerequisite {e:?}"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn multiple_orders() {
    check(1, vec![]);
    check(4, vec![]);
    check(2, vec![vec![1, 0]]);
    check(5, vec![vec![1, 0], vec![2, 0], vec![3, 1], vec![3, 2]]);
    check(3, vec![vec![0, 1], vec![1, 2]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn cyclic_component() {
    assert!(Solution::find_order(2, vec![vec![0, 1], vec![1, 0]]).is_empty());
    assert!(Solution::find_order(4, vec![vec![1, 3], vec![3, 1], vec![2, 0]]).is_empty());
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn every_three_course_graph() {
    // Enumerate the six candidate orders independently of the scheduling algorithm.
    let pairs = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];
    for mask in 0..64 {
        let edges: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, &(a, b))| vec![a, b])
            .collect();
        let possible = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ]
        .iter()
        .any(|rank| {
            edges
                .iter()
                .all(|e| rank[e[1] as usize] < rank[e[0] as usize])
        });
        if possible {
            check(3, edges);
        } else {
            assert!(Solution::find_order(3, edges).is_empty(), "mask {mask}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0210")]
fn long_dependencies_and_no_partial_schedule_on_failure() {
    let mut chain: Vec<_> = (1..2000).map(|i| vec![i - 1, i]).collect();
    check(2000, chain.clone());
    chain.push(vec![1000, 0]);
    assert!(Solution::find_order(2000, chain).is_empty());
}
