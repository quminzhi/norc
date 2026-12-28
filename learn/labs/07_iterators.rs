// Compare C++ range-for loops using const auto& and auto&. Consuming a Rust
// vector with into_iter() also transfers ownership of its elements.

fn uppercase_long_words(mut words: Vec<String>) -> Vec<String> {
    let lengths: Vec<_> = words.iter().map(String::len).collect();
    println!("Borrowed lengths {lengths:?}");

    for word in words.iter_mut() {
        word.make_ascii_uppercase();
    }
    println!("Edited in place {words:?}");
    // Try iter() here. Why would collecting Vec<String> require another step?
    words.into_iter().filter(|word| word.len() > 2).collect()
}

fn main() {
    let words = vec!["a".into(), "few".into(), "words".into()];
    println!("Kept by value {:?}", uppercase_long_words(words));
}

#[test]
fn filter_preserves_order() {
    let words = vec!["red".into(), "or".into(), "blue".into()];
    assert_eq!(uppercase_long_words(words), ["RED", "BLUE"]);
}
