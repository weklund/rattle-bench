#[derive(Debug, Clone, PartialEq)]
struct Point { x: u32, y: u32 }
fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("{:?} {}", a, a == b);
}
