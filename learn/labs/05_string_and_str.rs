// std::string_view can start at any byte. A Rust &str must be valid UTF-8.
// String owns the bytes. A view borrows them.

fn first_char(text: &str) -> Option<&str> {
    let first = text.chars().next()?;
    text.get(..first.len_utf8())
}

fn main() {
    let name = String::from("éclair");
    println!(
        "{} bytes, {} Unicode scalar values",
        name.len(),
        name.chars().count()
    );
    println!("First byte as text = {:?}", name.get(..1));
    println!("First scalar as text = {:?}", first_char(&name));
    // Try "e\u{301}clair". How many scalar values make up the first visible letter?
}

#[test]
fn prefix_ends_at_a_utf8_boundary() {
    assert_eq!(first_char(""), None);
    assert_eq!(first_char("éclair"), Some("é"));
    assert_eq!(first_char("e\u{301}clair"), Some("e"));
    assert_eq!(first_char("🦀!"), Some("🦀"));
}
