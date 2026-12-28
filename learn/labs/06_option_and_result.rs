// Compare std::optional and C++23 std::expected. A setting can be absent,
// present and valid, or present and invalid. Preserve all three outcomes.

use std::num::ParseIntError;

fn read_limit(setting: Option<&str>) -> Result<Option<u16>, ParseIntError> {
    match setting {
        None => Ok(None),
        Some(text) => Ok(Some(text.parse()?)),
    }
}

fn main() {
    for setting in [None, Some("0"), Some("abc"), Some("65536")] {
        println!("{setting:?} -> {:?}", read_limit(setting));
    }
    // Try replacing the match with setting.map(str::parse).transpose().
    // Which type does map produce before transpose swaps the two layers?
}

#[test]
fn missing_zero_and_invalid_are_distinct() {
    assert_eq!(read_limit(None), Ok(None));
    assert_eq!(read_limit(Some("0")), Ok(Some(0)));
    assert!(read_limit(Some("-1")).is_err());
    assert!(read_limit(Some("65536")).is_err());
}
