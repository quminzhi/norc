// Rc shares ownership on one thread. Like copying std::shared_ptr, cloning
// an Rc keeps the same allocation. RefCell checks borrows at runtime.

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let score = Rc::new(RefCell::new(4));
    let peer = Rc::clone(&score);
    let reader = score.borrow();
    println!("Owners = {}, score = {reader}", Rc::strong_count(&score));
    println!("Can peer write? {}", peer.try_borrow_mut().is_ok());

    drop(reader);
    *peer.borrow_mut() += 1;
    drop(peer);
    println!(
        "Owners = {}, score = {}",
        Rc::strong_count(&score),
        score.borrow()
    );
    // Try delaying drop(reader) until after the write. How does borrow_mut fail?
}

#[test]
fn shared_read_delays_writes() {
    let cell = RefCell::new(0);
    let reader = cell.borrow();
    assert!(cell.try_borrow_mut().is_err());
    drop(reader);
    assert!(cell.try_borrow_mut().is_ok());
}
