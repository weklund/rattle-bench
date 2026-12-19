// Allocation and parsing: tokenize a generated text and evaluate integer expressions.
fn main() {
    let mut text = String::new();
    for i in 0..20000u32 {
        if i > 0 {
            text.push(' ');
        }
        text.push_str(&format!("{}+{}*{}", i % 97, (i * 3) % 89, (i * 7) % 83));
    }
    let start = std::time::Instant::now();
    let mut total = 0i64;
    for part in text.split_whitespace() {
        let mut nums = [0i64; 3];
        let mut n = 0usize;
        let mut cur = 0i64;
        let mut in_num = false;
        for b in part.bytes() {
            if b.is_ascii_digit() {
                cur = cur * 10 + (b - b'0') as i64;
                in_num = true;
            } else if in_num {
                nums[n] = cur;
                n += 1;
                cur = 0;
                in_num = false;
            }
        }
        if in_num {
            nums[n] = cur;
        }
        total = total.wrapping_add(nums[0] + nums[1] * nums[2]);
    }
    let ns = start.elapsed().as_nanos();
    println!("{total} {ns}");
}
