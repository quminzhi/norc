// Set a breakpoint on the addition and step through the loop.
fn sum(values: &[i32]) -> i64 {
    let mut total = 0;
    for &value in values {
        total += i64::from(value);
    }
    total
}

fn main() {
    let values = [3, -1, 4, 2];
    println!("sum = {}", sum(&values));
}

#[test]
fn sum_handles_empty_and_large_inputs() {
    assert_eq!(sum(&[]), 0);
    assert_eq!(sum(&[3, -1, 4, 2]), 8);
    assert_eq!(sum(&[i32::MAX, 1]), i64::from(i32::MAX) + 1);
}
