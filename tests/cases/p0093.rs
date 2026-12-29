struct Solution;

#[track_caller]
fn check(s: &str, expected: &[&str]) {
    let mut actual = Solution::restore_ip_addresses(s.into());
    actual.sort_unstable();
    let mut expected = expected.to_vec();
    expected.sort_unstable();
    assert_eq!(actual, expected, "input: {s}");
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn alternative_splits() {
    check("25525511135", &["255.255.11.135", "255.255.111.35"]);
    check(
        "101023",
        &[
            "1.0.10.23",
            "1.0.102.3",
            "10.1.0.23",
            "10.10.2.3",
            "101.0.2.3",
        ],
    );
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn zeros_and_field_limits() {
    check("0000", &["0.0.0.0"]);
    check("010010", &["0.10.0.10", "0.100.1.0"]);
    check("255255255255", &["255.255.255.255"]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn impossible_inputs() {
    check("111", &[]);
    check("1111111111111", &[]);
    check("256256256256", &[]);
    check("00000", &[]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn minimum_fields_and_invalid_three_digit_limits() {
    check("1001", &["1.0.0.1"]);
    check("0010", &["0.0.1.0"]);
    check("00010", &["0.0.0.10"]);
    check("1110", &["1.1.1.0"]);
    check("111111111256", &[]);
    check("255254253252", &["255.254.253.252"]);
    check("12345678901234567890", &[]);
}

#[test]
#[cfg_attr(not(feature = "practice"), ignore = "cargo lc p0093")]
fn all_ways_to_place_three_cuts_in_mixed_digits() {
    for text in [
        "11111111",
        "172162541",
        "255050115",
        "0101010",
        "010100",
        "99999999",
        "2552550255",
    ] {
        let mut expected = Vec::new();
        for i in 1..text.len() {
            for j in i + 1..text.len() {
                for k in j + 1..text.len() {
                    let fields = [&text[..i], &text[i..j], &text[j..k], &text[k..]];
                    if fields
                        .iter()
                        .all(|field| field.parse::<u8>().is_ok_and(|v| v.to_string() == *field))
                    {
                        expected.push(fields.join("."));
                    }
                }
            }
        }
        let mut actual = Solution::restore_ip_addresses(text.into());
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "{text}");
    }
}
