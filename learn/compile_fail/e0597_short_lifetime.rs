// Only the returned line needs to live as long as the input text.
// Tying the lookup key to the same lifetime makes its short scope matter.
#[cfg(not(fixed))]
fn find<'a>(text: &'a str, key: &'a str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(key))
}

#[cfg(fixed)]
fn find<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(key))
}

fn main() {
    let config = String::from("size=2");
    let entry = {
        let prefix = String::from("size=");
        find(&config, &prefix)
    };
    println!("{entry:?}");
}
