fn first<'a>(left: &'a str, _right: &'a str) -> &'a str { left }
fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    println!("{}", first(&a, &b));
}
