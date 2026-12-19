fn identity<T>(value: T) -> T { value }
fn main() {
    println!("{}", identity(7u32) + identity(5u32));
}
