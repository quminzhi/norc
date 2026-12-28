// push may reallocate the buffer. Finish reading first, or borrow again after the push.
fn main() {
    let mut names = vec![String::from("Ada")];
    let first = &names[0];

    #[cfg(fixed)]
    println!("{first}");
    names.push(String::from("Lin"));
    #[cfg(not(fixed))]
    println!("{first}");
}
