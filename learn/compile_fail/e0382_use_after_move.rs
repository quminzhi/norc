// A C++ string can be read in its moved-from state. Rust invalidates the old binding.
fn main() {
    let source = String::from("rust");
    let destination = source;

    #[cfg(not(fixed))]
    println!("{source}");
    #[cfg(fixed)]
    println!("{destination}");

    assert_eq!(destination.len(), 4);
}
