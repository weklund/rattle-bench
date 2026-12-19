// Same text generation as parse, timed on its own. No parse loop.
fn main() {
    let start = std::time::Instant::now();
    let mut text = String::new();
    for i in 0..20000u32 {
        if i > 0 {
            text.push(' ');
        }
        text.push_str(&format!("{}+{}*{}", i % 97, (i * 3) % 89, (i * 7) % 83));
    }
    let ns = start.elapsed().as_nanos();
    println!("{} {ns}", text.len());
}
