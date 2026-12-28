// A C++ string_view can dangle when its backing string dies. The lifetime
// below ties the returned slice to the input text. The prefix can die sooner.

fn matching_line<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(prefix))
}

fn main() {
    let text = String::from("color=blue\nsize=small");
    let result = {
        let key = String::from("size=");
        matching_line(&text, &key)
    };
    println!("After the key was dropped, the line is {result:?}");
    // Try changing prefix to &'a str. Why does the print stop compiling?
}

#[test]
fn matches_only_at_the_start_of_a_line() {
    assert_eq!(matching_line("x=2\ny=3", "y="), Some("y=3"));
    assert_eq!(matching_line("x=2", "2"), None);
}
