fn main() {
    let mut value = 7u32;
    let ptr = &mut value as *mut u32;
    unsafe { *ptr += 5; }
    println!("{}", value);
}
