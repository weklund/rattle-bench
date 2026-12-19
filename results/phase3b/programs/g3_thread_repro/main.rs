// Minimal thread spawn and join.
fn main() {
    let handle = std::thread::spawn(|| 7u64);
    let value = handle.join().unwrap();
    println!("{value}");
}
