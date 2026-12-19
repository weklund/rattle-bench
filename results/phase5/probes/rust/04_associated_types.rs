trait Produce { type Item; fn produce(&self) -> Self::Item; }
struct Factory;
impl Produce for Factory {
    type Item = u32;
    fn produce(&self) -> Self::Item { 9 }
}
fn main() { println!("{}", Factory.produce()); }
