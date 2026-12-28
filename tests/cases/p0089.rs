struct Solution;

fn check(n: i32) {
    let code = Solution::gray_code(n);
    let count = 1usize << n;
    assert_eq!(code.len(), count);
    assert_eq!(code[0], 0);
    let mut seen = vec![false; count];
    for (i, &v) in code.iter().enumerate() {
        assert!(
            (0..count as i32).contains(&v),
            "value outside {n} bits: {v}"
        );
        assert!(!seen[v as usize], "repeated {v}");
        seen[v as usize] = true;
        let next = code[(i + 1) % count];
        assert_eq!(
            (v ^ next).count_ones(),
            1,
            "{v} and {next} are not neighbors"
        );
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0089")]
fn one_bit() {
    check(1);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0089")]
fn small_cycles() {
    check(2);
    check(3);
    check(4);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0089")]
fn larger_cycles() {
    check(7);
    check(12);
}
