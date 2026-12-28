// A shared borrow lets a reader inspect a vector, like a C++ const reference.
// Rust checks whether a reference could outlive a reallocation.

fn main() {
    let mut queue = vec![String::from("first")];
    let first = &queue[0];
    let other_reader = &queue[0];
    println!("Both readers see {first} and {other_reader}");

    // This push may move the elements. Both readers have had their last use.
    queue.push(String::from("second"));
    // Try moving the println! above to this line. Why does the push fail to compile?
    println!("After push, the owner sees {queue:?}");
    assert_eq!(queue, ["first", "second"]);
}

#[test]
fn owner_can_mutate_after_the_last_read() {
    main();
}
