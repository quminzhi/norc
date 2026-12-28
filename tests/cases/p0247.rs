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
