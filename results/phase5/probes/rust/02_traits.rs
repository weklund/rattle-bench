trait Scale { fn scale(&self, n: u32) -> u32; }
struct Num(u32);
impl Scale for Num { fn scale(&self, n: u32) -> u32 { self.0 * n } }
fn apply(item: &impl Scale) -> u32 { item.scale(3) }
fn main() { println!("{}", apply(&Num(4))); }
