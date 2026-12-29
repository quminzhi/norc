struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn short_fences() {
    assert_eq!(Solution::num_ways(1, 1), 1);
    assert_eq!(Solution::num_ways(1, 7), 7);
    assert_eq!(Solution::num_ways(2, 3), 9);
    assert_eq!(Solution::num_ways(3, 2), 6);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn run_limit() {
    assert_eq!(Solution::num_ways(3, 1), 0);
    assert_eq!(Solution::num_ways(7, 1), 0);
    assert_eq!(Solution::num_ways(4, 2), 10);
    assert_eq!(Solution::num_ways(5, 3), 180);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn short_fences_match_enumeration() {
    for colors in 1_i32..=4 {
        for length in 2..=6 {
            let ways = (0..colors.pow(length))
                .filter(|&code| {
                    let posts: Vec<_> = (0..length)
                        .map(|i| (code / colors.pow(i)) % colors)
                        .collect();
                    posts.windows(3).all(|p| p[0] != p[1] || p[1] != p[2])
                })
                .count();
            assert_eq!(
                Solution::num_ways(length as i32, colors),
                ways as i32,
                "{length} posts and {colors} colors"
            );
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0276")]
fn counts_near_integer_limits() {
    assert_eq!(Solution::num_ways(1, 100_000), 100_000);
    assert_eq!(Solution::num_ways(2, 46_340), 2_147_395_600);
    assert_eq!(Solution::num_ways(43, 2), 1_402_817_466);
    assert_eq!(Solution::num_ways(50, 1), 0);
}
