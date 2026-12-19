fn apply_fn<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 { f(x) }
fn apply_mut<F: FnMut(u32) -> u32>(mut f: F, x: u32) -> u32 { f(x) }
fn main() {
    let base = 10u32;
    let add = |x| x + base;
    let mut total = 0u32;
    let mut bump = |x| { total += x; total };
    let owned = String::from("ab");
    let take = move || owned.len();
    println!("{} {} {}", apply_fn(add, 2), apply_mut(bump, 3), take());
}
