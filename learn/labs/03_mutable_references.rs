// C++ permits two int& parameters to refer to the same integer.
// Each Rust &mut gives exclusive access for the duration of the borrow.

fn transfer_one(from: &mut u32, to: &mut u32) {
    *from -= 1;
    *to += 1;
}

fn main() {
    let mut counts = [3, 5];
    println!("Before transfer {counts:?}");
    let (left, right) = counts.split_at_mut(1);
    transfer_one(&mut left[0], &mut right[0]);
    println!("After transfer  {counts:?}");
    assert_eq!(counts, [2, 6]);
    // Try passing &mut left[0] twice. Which two borrows would overlap?
}

#[test]
fn transfer_preserves_the_total() {
    let (mut a, mut b) = (1, 0);
    transfer_one(&mut a, &mut b);
    assert_eq!((a, b), (0, 1));
}
