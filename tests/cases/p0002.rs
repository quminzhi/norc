struct Solution;

#[path = "../common/list.rs"]
mod list_support;
use list_support::{list, ListNode};

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn same_length() {
    assert_eq!(
        Solution::add_two_numbers(list(&[2, 4, 3]), list(&[5, 6, 4])),
        list(&[7, 0, 8])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[0]), list(&[0])),
        list(&[0])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[7]), list(&[9])),
        list(&[6, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn unequal_lengths_and_carries() {
    assert_eq!(
        Solution::add_two_numbers(list(&[0]), list(&[2, 1])),
        list(&[2, 1])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[8, 1, 2]), list(&[5])),
        list(&[3, 2, 2])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[1]), list(&[9, 9, 9])),
        list(&[0, 0, 0, 1])
    );
    assert_eq!(
        Solution::add_two_numbers(list(&[9, 9, 9, 9, 9, 9, 9]), list(&[9, 9, 9, 9])),
        list(&[8, 9, 9, 9, 0, 0, 0, 1])
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn longer_than_machine_integers() {
    let mut expected = [0; 101];
    expected[100] = 1;
    assert_eq!(
        Solution::add_two_numbers(list(&[9; 100]), list(&[1])),
        list(&expected)
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn internal_zeroes_and_restarted_carries() {
    for (a, b, expected) in [
        (vec![8, 0, 9], vec![2, 0, 1], vec![0, 1, 0, 1]),
        (vec![9, 9, 0, 8], vec![1], vec![0, 0, 1, 8]),
        (vec![0, 0, 1], vec![0], vec![0, 0, 1]),
        (vec![5, 4, 9, 1], vec![5, 5, 1], vec![0, 0, 1, 2]),
    ] {
        assert_eq!(
            Solution::add_two_numbers(list(&a), list(&b)),
            list(&expected)
        );
        assert_eq!(
            Solution::add_two_numbers(list(&b), list(&a)),
            list(&expected)
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0002")]
fn every_pair_of_one_digit_numbers() {
    for a in 0..=9 {
        for b in 0..=9 {
            let digits = (a + b)
                .to_string()
                .bytes()
                .rev()
                .map(|c| i32::from(c - b'0'))
                .collect::<Vec<_>>();
            assert_eq!(
                Solution::add_two_numbers(list(&[a]), list(&[b])),
                list(&digits),
                "{a}+{b}"
            );
        }
    }
}
