struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn one_and_two_digits() {
    let mut one = Solution::find_strobogrammatic(1);
    one.sort();
    assert_eq!(one, ["0", "1", "8"]);
    let mut two = Solution::find_strobogrammatic(2);
    two.sort();
    assert_eq!(two, ["11", "69", "88", "96"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn larger_lengths() {
    for (n, expected) in [(3, 12), (4, 20), (5, 60), (6, 100)] {
        let mut values = Solution::find_strobogrammatic(n);
        assert_eq!(values.len(), expected);
        values.sort_unstable();
        values.dedup();
        assert_eq!(values.len(), expected);
        for word in values {
            assert_eq!(word.len(), n as usize);
            assert!(!word.starts_with('0'));
            let rotated: String = word
                .chars()
                .rev()
                .map(|ch| match ch {
                    '6' => '9',
                    '9' => '6',
                    '0' | '1' | '8' => ch,
                    _ => panic!("invalid digit"),
                })
                .collect();
            assert_eq!(word, rotated);
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn exact_three_digit_set_includes_zero_in_the_middle() {
    let mut values = Solution::find_strobogrammatic(3);
    values.sort_unstable();
    assert_eq!(
        values,
        ["101", "111", "181", "609", "619", "689", "808", "818", "888", "906", "916", "986"]
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0247")]
fn long_even_and_odd_results_are_distinct_and_complete() {
    for (n, total) in [(7, 300), (8, 500), (9, 1500), (13, 37500), (14, 62500)] {
        let values = Solution::find_strobogrammatic(n);
        assert_eq!(values.len(), total);
        let mut unique = std::collections::HashSet::new();
        for value in &values {
            assert!(unique.insert(value), "duplicate {value}");
            assert_eq!(value.len(), n as usize);
            assert!(!value.starts_with('0'));
            assert!(
                value.bytes().zip(value.bytes().rev()).all(|pair| matches!(
                    pair,
                    (b'0', b'0') | (b'1', b'1') | (b'6', b'9') | (b'8', b'8') | (b'9', b'6')
                )),
                "{value}"
            );
        }
    }
}
