struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn unsorted_runs() {
    assert_eq!(Solution::longest_consecutive(vec![100, 4, 200, 1, 3, 2]), 4);
    assert_eq!(
        Solution::longest_consecutive(vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1]),
        9
    );
    assert_eq!(Solution::longest_consecutive(vec![-1, 1, 0, -2, 7]), 4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn duplicates_do_not_extend_runs() {
    assert_eq!(Solution::longest_consecutive(vec![1, 2, 0, 1]), 3);
    assert_eq!(Solution::longest_consecutive(vec![5, 5, 5]), 1);
    assert_eq!(Solution::longest_consecutive(vec![2, 3, 4, 6, 7, 7, 2]), 3);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn short_and_widely_spaced_inputs() {
    assert_eq!(Solution::longest_consecutive(vec![]), 0);
    assert_eq!(Solution::longest_consecutive(vec![42]), 1);
    assert_eq!(
        Solution::longest_consecutive(vec![-1000000000, 1000000000]),
        1
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn longest_run_changes_when_a_gap_is_bridged_late() {
    for missing in -4..=4 {
        let mut nums: Vec<_> = (-5..=5).filter(|&x| x != missing).collect();
        nums.reverse();
        assert_eq!(
            Solution::longest_consecutive(nums.clone()),
            5 + i32::abs(missing)
        );
        nums.extend([missing, missing]);
        assert_eq!(Solution::longest_consecutive(nums), 11);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0128")]
fn separated_extreme_runs_and_many_duplicate_starts() {
    let low = -1_000_000_000;
    let high = 1_000_000_000;
    assert_eq!(
        Solution::longest_consecutive(vec![high, low, low + 2, high - 1, low + 1]),
        3
    );
    let mut repeated = vec![-50_000; 50_000];
    repeated.extend((-49_999..=0).rev());
    assert_eq!(Solution::longest_consecutive(repeated), 50_001);
}
