struct Solution;

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn precedence_and_signs() {
    assert_eq!(Solution::calculate("3+2*2".to_owned()), 7);
    assert_eq!(Solution::calculate(" 3/2 ".to_owned()), 1);
    assert_eq!(Solution::calculate(" 3+5 / 2 ".to_owned()), 5);
    assert_eq!(Solution::calculate("14-3/2".to_owned()), 13);
    assert_eq!(Solution::calculate("2-5*3+12/5".to_owned()), -11);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn left_associative() {
    assert_eq!(Solution::calculate("18/3/2".to_owned()), 3);
    assert_eq!(Solution::calculate("12/5*3".to_owned()), 6);
    assert_eq!(Solution::calculate("42".to_owned()), 42);
    assert_eq!(Solution::calculate("0+0".to_owned()), 0);
    assert_eq!(Solution::calculate("2147483647".to_owned()), i32::MAX);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn truncate_each_signed_term_before_its_next_operation() {
    for (expr, want) in [
        ("0-7/3*2", -4),
        ("8-9/2/2", 6),
        ("14-9*5/2+3", -5),
        ("1-2-3-4", -8),
        ("17/5*3/4", 2),
        ("3*0/7+8/9*10", 0),
    ] {
        assert_eq!(Solution::calculate(expr.into()), want, "{expr}");
    }
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0227")]
fn multi_digit_operands_spaces_and_i32_boundary_results() {
    for (expr, want) in [
        ("  120  /  10  * 30 +  2 ", 362),
        ("10000/  100 - 99", 1),
        ("2147483640+7", i32::MAX),
        ("0-2147483647-1", i32::MIN),
        ("  46340 * 46340 - 2147395500  ", 100),
        ("0/2147483647", 0),
    ] {
        assert_eq!(Solution::calculate(expr.into()), want, "{expr}");
    }
}
