trait Speak { fn speak(&self) -> u32; }
struct A;
struct B;
impl Speak for A { fn speak(&self) -> u32 { 2 } }
impl Speak for B { fn speak(&self) -> u32 { 5 } }
fn call(item: &dyn Speak) -> u32 { item.speak() }
fn main() {
    let boxed: Box<dyn Speak> = Box::new(B);
    println!("{}", call(&A) + boxed.speak());
}
