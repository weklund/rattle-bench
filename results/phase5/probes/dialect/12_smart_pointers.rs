use std::cell::RefCell;
use std::rc::Rc;
fn main() {
    let boxed = Box::new(4u32);
    let shared = Rc::new(RefCell::new(3u32));
    *shared.borrow_mut() += 2;
    let again = Rc::clone(&shared);
    println!("{} {} {}", boxed, shared.borrow(), Rc::strong_count(&again));
}
