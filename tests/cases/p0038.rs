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
