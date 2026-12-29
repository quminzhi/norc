struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn one_or_two_centers() {
    let mut items = Solution::find_min_height_trees(4, vec![vec![1, 0], vec![1, 2], vec![1, 3]]);
    items.sort_unstable();
    assert_eq!(items, vec![1]);
    let mut items = Solution::find_min_height_trees(
        6,
        vec![vec![3, 0], vec![3, 1], vec![3, 2], vec![3, 4], vec![5, 4]],
    );
    items.sort_unstable();
    assert_eq!(items, vec![3, 4]);
    let mut items =
        Solution::find_min_height_trees(5, vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 4]]);
    items.sort_unstable();
    assert_eq!(items, vec![2]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn small_and_skewed() {
    let mut items = Solution::find_min_height_trees(1, vec![]);
    items.sort_unstable();
    assert_eq!(items, vec![0]);
    let mut items = Solution::find_min_height_trees(2, vec![vec![1, 0]]);
    items.sort_unstable();
    assert_eq!(items, vec![0, 1]);
    let mut items = Solution::find_min_height_trees(
        6,
        vec![vec![0, 2], vec![1, 2], vec![1, 3], vec![4, 3], vec![4, 5]],
    );
    items.sort_unstable();
    assert_eq!(items, vec![1, 3]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn paths_of_both_parities_with_reversed_edges() {
    for n in 3..=17 {
        let edges = (1..n).rev().map(|i| vec![i, i - 1]).collect();
        let mut centers = Solution::find_min_height_trees(n, edges);
        centers.sort_unstable();
        assert_eq!(centers, ((n - 1) / 2..=n / 2).collect::<Vec<_>>(), "n={n}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0310")]
fn high_degree_hub_can_be_far_from_the_center() {
    for tail in 2..=7 {
        let mut edges: Vec<_> = (1..=8).map(|i| vec![0, i]).collect();
        edges.push(vec![0, 9]);
        edges.extend((9..8 + tail).map(|i| vec![i + 1, i]));
        // A longest path runs from any leaf through 0, 9, ... to the far end.
        let diameter = tail + 1;
        let expected: Vec<_> = (diameter / 2..=(diameter + 1) / 2)
            .map(|offset| if offset == 1 { 0 } else { offset + 7 })
            .collect();
        let mut centers = Solution::find_min_height_trees(9 + tail, edges);
        centers.sort_unstable();
        assert_eq!(centers, expected, "tail={tail}");
    }
}
