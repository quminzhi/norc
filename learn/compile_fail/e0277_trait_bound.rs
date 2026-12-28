// iter yields &String. into_iter moves each owned String into the output vector.
fn main() {
    let words = vec![String::from("one"), String::from("two")];

    #[cfg(not(fixed))]
    let reversed: Vec<String> = words.iter().rev().collect();
    #[cfg(fixed)]
    let reversed: Vec<String> = words.into_iter().rev().collect();

    println!("{reversed:?}");
}
