use std::sync::atomic::{AtomicU64, Ordering};
fn main() {
    let value = AtomicU64::new(1);
    value.fetch_add(4, Ordering::SeqCst);
    println!("{}", value.load(Ordering::SeqCst));
}
