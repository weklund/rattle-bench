use std::env;
use std::fs;
fn main() {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    fs::write(path, "payload").unwrap();
    let text = fs::read_to_string(path).unwrap();
    println!("{} {}", args.len() - 1, text);
}
