struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn not_always_every_other_house() {
    assert_eq!(Solution::rob(vec![1, 2, 3, 1]), 4);
    assert_eq!(Solution::rob(vec![2, 7, 9, 3, 1]), 12);
    assert_eq!(Solution::rob(vec![2, 1, 1, 2]), 4);
    assert_eq!(Solution::rob(vec![4, 7, 4]), 8);
    assert_eq!(Solution::rob(vec![5, 1, 1, 5, 1, 1, 5]), 15);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn small_and_maximum_streets() {
    assert_eq!(Solution::rob(vec![0]), 0);
    assert_eq!(Solution::rob(vec![100]), 100);
    assert_eq!(Solution::rob(vec![9, 1]), 9);
    assert_eq!(Solution::rob(vec![0; 100]), 0);
    assert_eq!(Solution::rob(vec![400; 100]), 20_000);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn all_short_streets_match_the_best_legal_subset() {
    for code in 0..3_usize.pow(6) {
        let nums: Vec<i32> = (0..6)
            .map(|i| [0, 1, 4][code / 3_usize.pow(i) % 3])
            .collect();
        let mut best = 0;
        for mask in 0..64 {
            if mask & (mask << 1) != 0 {
                continue;
            }
            let total = (0..6)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| nums[i])
                .sum();
            best = best.max(total);
        }
        assert_eq!(Solution::rob(nums.clone()), best, "street {nums:?}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0198")]
fn distant_endpoints_are_independent() {
    for length in [3, 4, 5, 50, 99, 100] {
        let mut street = vec![0; length];
        street[0] = 400;
        street[length - 1] = 399;
        assert_eq!(Solution::rob(street), 799);
    }
}
