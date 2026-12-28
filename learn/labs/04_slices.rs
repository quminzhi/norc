// A slice borrows a contiguous range, like std::span<const int> in C++20.
// The same function accepts a whole array or part of a vector.

fn spread(values: &[i32]) -> Option<i64> {
    let low = *values.iter().min()?;
    let high = *values.iter().max()?;
    Some(i64::from(high) - i64::from(low))
}

fn main() {
    let readings = [1, 7, 4, 8, 20];
    let history = Vec::from(readings);
    let window = &history[1..4];
    println!("All {readings:?} -> {:?}", spread(&readings));
    println!("Window {window:?} -> {:?}", spread(window));
    // Try 1..=4 and 2..2. How do the endpoints affect the borrowed length?
}

#[test]
fn empty_and_extreme_ranges() {
    assert_eq!(spread(&[7, 4, 8]), Some(4));
    assert_eq!(spread(&[]), None);
    assert_eq!(spread(&[i32::MIN, i32::MAX]), Some(4_294_967_295));
}
