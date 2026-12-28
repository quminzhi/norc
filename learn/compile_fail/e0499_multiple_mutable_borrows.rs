// Indexing twice borrows the same slice twice. split_at_mut proves disjointness.
fn main() {
    let mut counts = [2, 5];

    #[cfg(not(fixed))]
    std::mem::swap(&mut counts[0], &mut counts[1]);
    #[cfg(fixed)]
    {
        let (left, right) = counts.split_at_mut(1);
        std::mem::swap(&mut left[0], &mut right[0]);
    }

    assert_eq!(counts, [5, 2]);
}
