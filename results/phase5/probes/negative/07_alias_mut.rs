fn main() {
    let mut value = 1u32;
    let a = &mut value;
    let b = &mut value;
    *a += 1;
    *b += 1;
    println!("{}", value);
}
