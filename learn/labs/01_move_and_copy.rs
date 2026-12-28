// C++ copies std::string on assignment from an lvalue. Rust moves a String.
// Predict which assignments leave their source usable.

fn main() {
    let original = String::from("rust");
    let size = original.len();
    let saved_size = size; // usize implements Copy.
    let snapshot = original.clone();
    let mut current = original;

    // Try uncommenting this line. Which binding owns the original buffer now?
    // println!("{original}");
    current.push('!');
    println!(
        "{snapshot} ({size} bytes) -> {current} ({} bytes)",
        current.len()
    );
    assert_eq!(size, saved_size);
    assert_eq!(snapshot, "rust");
    assert_eq!(current, "rust!");
}

#[test]
fn clone_keeps_the_old_text() {
    main();
}
