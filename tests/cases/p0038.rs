struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn seed_and_first_descriptions() {
    assert_eq!(Solution::count_and_say(1), "1");
    assert_eq!(Solution::count_and_say(2), "11");
    assert_eq!(Solution::count_and_say(3), "21");
    assert_eq!(Solution::count_and_say(4), "1211");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn separate_repeated_runs() {
    assert_eq!(Solution::count_and_say(5), "111221");
    assert_eq!(Solution::count_and_say(6), "312211");
    assert_eq!(Solution::count_and_say(7), "13112221");
    assert_eq!(Solution::count_and_say(8), "1113213211");
    assert_eq!(Solution::count_and_say(10), "13211311123113112211");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn long_runs_at_the_beginning_and_end() {
    assert_eq!(Solution::count_and_say(9), "31131211131221");
    assert_eq!(Solution::count_and_say(11), "11131221133112132113212221");
    assert_eq!(
        Solution::count_and_say(12),
        "3113112221232112111312211312113211"
    );
    assert_eq!(Solution::count_and_say(30).len(), 4462);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0038")]
fn decode_each_term_back_to_its_predecessor() {
    let mut previous = String::from("1");
    for n in 2..=30 {
        let term = Solution::count_and_say(n);
        let mut decoded = String::new();
        let mut last = None;
        let (pairs, remainder) = term.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty(), "missing digit at term {n}");
        for &[count, digit] in pairs {
            assert!(matches!(count, b'1'..=b'3'));
            assert_ne!(last, Some(digit), "split run at term {n}");
            last = Some(digit);
            decoded.extend(std::iter::repeat_n(
                char::from(digit),
                usize::from(count - b'0'),
            ));
        }
        assert_eq!(decoded, previous, "term {n}");
        previous = term;
    }
}
