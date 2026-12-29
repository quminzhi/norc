struct Solution;

#[track_caller]
fn check(n: i32, mut expected: Vec<&str>) {
    let mut actual = Solution::generate_parenthesis(n);
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn small_complete_sets() {
    check(1, vec!["()"]);
    check(2, vec!["(())", "()()"]);
    check(3, vec!["((()))", "(()())", "(())()", "()(())", "()()()"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn larger_sets_are_complete_unique_and_balanced() {
    for (n, count) in [(4, 14), (5, 42), (6, 132), (7, 429), (8, 1430)] {
        let words = Solution::generate_parenthesis(n);
        assert_eq!(words.len(), count);
        let unique: std::collections::HashSet<_> = words.iter().collect();
        assert_eq!(unique.len(), count);
        for word in words {
            assert_eq!(word.len(), 2 * n as usize);
            let mut open = 0;
            for c in word.chars() {
                match c {
                    '(' => open += 1,
                    ')' => open -= 1,
                    _ => panic!("unexpected character: {c}"),
                }
                assert!(open >= 0, "unmatched closing parenthesis in {word}");
            }
            assert_eq!(open, 0, "unmatched opening parenthesis in {word}");
        }
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn counts_by_number_of_immediate_peaks() {
    // Each "()" is a peak. Counts for a given peak count are Narayana numbers.
    for (n, expected) in [
        (4, vec![1, 6, 6, 1]),
        (5, vec![1, 10, 20, 10, 1]),
        (6, vec![1, 15, 50, 50, 15, 1]),
    ] {
        let mut counts = vec![0; n];
        for word in Solution::generate_parenthesis(n as i32) {
            let peaks = word.matches("()").count();
            assert!((1..=n).contains(&peaks));
            counts[peaks - 1] += 1;
        }
        assert_eq!(counts, expected);
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0022")]
fn smaller_calls_after_larger_ones_are_independent() {
    for n in [8, 2, 7, 1, 5, 3] {
        let words = Solution::generate_parenthesis(n);
        let pairs = n as usize;
        assert!(words.iter().all(|word| word.len() == pairs * 2));
        assert!(words.contains(&"()".repeat(pairs)));
        assert!(words.contains(&("(".repeat(pairs) + &")".repeat(pairs))));
    }
}
