use std::sync::mpsc;
use std::thread;
fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(11u32).unwrap(); }).join().unwrap();
    println!("{}", rx.recv().unwrap());
}
