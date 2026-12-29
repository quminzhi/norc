struct Solution;

#[track_caller]
fn check(nums: Vec<i32>, mut expected: Vec<Vec<i32>>) {
    let mut actual = Solution::permute(nums);

    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn three_elements() {
    check(
        vec![1, 2, 3],
        vec![
            vec![1, 2, 3],
            vec![1, 3, 2],
            vec![2, 1, 3],
            vec![2, 3, 1],
            vec![3, 1, 2],
            vec![3, 2, 1],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn short_inputs() {
    check(vec![7], vec![vec![7]]);
    check(vec![0, 1], vec![vec![0, 1], vec![1, 0]]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn unsorted_and_negative() {
    check(vec![2, -1], vec![vec![-1, 2], vec![2, -1]]);
    check(
        vec![0, 2, -3],
        vec![
            vec![-3, 0, 2],
            vec![-3, 2, 0],
            vec![0, -3, 2],
            vec![0, 2, -3],
            vec![2, -3, 0],
            vec![2, 0, -3],
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn larger_permutations_cover_each_order_exactly_once() {
    let input = [10, -1, 0, 3, -10, 2];
    for (len, count) in [(4, 24), (5, 120), (6, 720)] {
        let answers = Solution::permute(input[..len].to_vec());
        assert_eq!(answers.len(), count);
        let unique: std::collections::BTreeSet<_> = answers.iter().collect();
        assert_eq!(unique.len(), count);
        let mut expected = input[..len].to_vec();
        expected.sort_unstable();
        for mut word in answers {
            word.sort_unstable();
            assert_eq!(word, expected);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0046")]
fn arrangement_set_is_independent_of_input_order() {
    let mut values = vec![0, -10, 7, 10];
    let mut expected = vec![vec![]];
    for &value in &values {
        let mut expanded = Vec::new();
        for word in expected {
            for position in 0..=word.len() {
                let mut next = word.clone();
                next.insert(position, value);
                expanded.push(next);
            }
        }
        expected = expanded;
    }
    for _ in 0..values.len() {
        values.rotate_left(1);
        check(values.clone(), expected.clone());
    }
}
